import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import type { AppSettings, Profile, VaultClient } from "./api/types";

function profile(id: string, name: string): Profile {
  return { id, display_name: name };
}

const savedSettings: AppSettings = {
  machine_role: "admin",
  sync_enabled: true,
  operator_email: "it@vipa.vn",
  operator_label: "it@vipa.vn",
};

function client(partial: Partial<VaultClient> = {}): VaultClient {
  return {
    listProfiles: vi.fn().mockResolvedValue([]),
    createVault: vi.fn().mockResolvedValue(profile("1", "Fishery")),
    openVault: vi.fn().mockResolvedValue(profile("1", "Fishery")),
    lockVault: vi.fn().mockResolvedValue(undefined),
    getAppSettings: vi.fn().mockResolvedValue(savedSettings),
    setOperatorEmail: vi.fn().mockResolvedValue(savedSettings),
    ...partial,
  };
}

describe("unlock", () => {
  it("asks for a vault name when none exist and has no email field", async () => {
    const api = client();
    render(<App client={api} />);

    expect(await screen.findByLabelText("Tên vault")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Tạo vault" })).toBeInTheDocument();
    expect(screen.queryByLabelText(/email/i)).not.toBeInTheDocument();
  });

  it("does not create a vault when the password is empty", async () => {
    const user = userEvent.setup();
    const api = client();
    render(<App client={api} />);

    await user.type(await screen.findByLabelText("Tên vault"), "Fishery");
    await user.click(screen.getByRole("button", { name: "Tạo vault" }));

    expect(screen.getByRole("alert")).toHaveTextContent("Nhập mật khẩu chính.");
    expect(api.createVault).not.toHaveBeenCalled();
  });

  it("creates a vault and shows it open", async () => {
    const user = userEvent.setup();
    const api = client();
    render(<App client={api} />);

    await user.type(await screen.findByLabelText("Tên vault"), "Fishery");
    await user.type(screen.getByLabelText("Mật khẩu chính"), "secret");
    await user.click(screen.getByRole("button", { name: "Tạo vault" }));

    expect(await screen.findByTestId("open-vault-name")).toHaveTextContent("Fishery");
    expect(api.createVault).toHaveBeenCalledWith("Fishery", "secret");
  });

  it("shows one vault as a label", async () => {
    const api = client({
      listProfiles: vi.fn().mockResolvedValue([profile("a", "Fishery")]),
    });
    render(<App client={api} />);

    expect(await screen.findByTestId("vault-name")).toHaveTextContent("Fishery");
    expect(screen.queryByTestId("vault-select")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Mở vault" })).toBeInTheDocument();
  });

  it("shows a selector when two vaults exist", async () => {
    const api = client({
      listProfiles: vi.fn().mockResolvedValue([
        profile("a", "Fishery"),
        profile("b", "Trading"),
      ]),
    });
    render(<App client={api} />);

    const select = await screen.findByTestId("vault-select");
    expect(select).toHaveDisplayValue("Fishery");
    expect(screen.getAllByRole("option")).toHaveLength(2);
  });

  it("asks for an operator email on first run and shows a label later", async () => {
    const user = userEvent.setup();
    const first = client({
      getAppSettings: vi.fn().mockResolvedValue({
        machine_role: "admin",
        sync_enabled: true,
        operator_email: null,
        operator_label: "shinkuro",
      }),
    });
    const { unmount } = render(<App client={first} />);
    expect(await screen.findByTestId("operator-email")).toBeInTheDocument();
    unmount();

    const later = client();
    render(<App client={later} />);
    expect(await screen.findByTestId("operator-label")).toHaveTextContent("it@vipa.vn");
    expect(screen.queryByTestId("operator-email")).not.toBeInTheDocument();
    expect(screen.getByLabelText("Mật khẩu chính")).toHaveAttribute("type", "password");
    expect(screen.getAllByRole("textbox")).toHaveLength(1);
    expect(user).toBeDefined();
  });

  it("viewer shell has no write or sync button", async () => {
    const user = userEvent.setup();
    const api = client({
      listProfiles: vi.fn().mockResolvedValue([profile("a", "Fishery")]),
      getAppSettings: vi.fn().mockResolvedValue({
        machine_role: "viewer",
        sync_enabled: false,
        operator_email: "ceo@vipa.vn",
        operator_label: "ceo@vipa.vn",
      }),
    });
    render(<App client={api} />);
    await user.type(await screen.findByLabelText("Mật khẩu chính"), "secret");
    await user.click(screen.getByRole("button", { name: "Mở vault" }));
    expect(await screen.findByTestId("role-badge")).toHaveTextContent("Chỉ đọc");
    expect(screen.queryByRole("button", { name: /đồng bộ|thêm|sửa|xoá/i })).not.toBeInTheDocument();
  });
});
