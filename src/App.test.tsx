import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import type { Profile, VaultClient } from "./api/types";

function profile(id: string, name: string): Profile {
  return { id, display_name: name };
}

function client(partial: Partial<VaultClient> = {}): VaultClient {
  return {
    listProfiles: vi.fn().mockResolvedValue([]),
    createVault: vi.fn().mockResolvedValue(profile("1", "Fishery")),
    openVault: vi.fn().mockResolvedValue(profile("1", "Fishery")),
    lockVault: vi.fn().mockResolvedValue(undefined),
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
});
