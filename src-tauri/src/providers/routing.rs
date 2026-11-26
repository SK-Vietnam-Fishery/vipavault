#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialTable {
    ServiceCredentials,
    OauthCredentials,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    V1 { table: CredentialTable },
    Skip { table: Option<CredentialTable> },
}

pub fn route(provider_type: &str, auth_scheme: &str) -> Route {
    match (provider_type, auth_scheme) {
        ("cpanel" | "directadmin", "api_token") => Route::V1 {
            table: CredentialTable::ServiceCredentials,
        },
        ("m365", "oauth2_client_credentials") => Route::Skip {
            table: Some(CredentialTable::OauthCredentials),
        },
        ("google_workspace", "oauth2_service_account") => Route::Skip {
            table: Some(CredentialTable::OauthCredentials),
        },
        _ => Route::Skip { table: None },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_api_token_uses_service_credentials() {
        for provider in ["cpanel", "directadmin"] {
            assert_eq!(
                route(provider, "api_token"),
                Route::V1 {
                    table: CredentialTable::ServiceCredentials
                }
            );
        }
    }

    #[test]
    fn oauth_is_not_service_credentials_and_v1_skips() {
        let m365 = route("m365", "oauth2_client_credentials");
        let google = route("google_workspace", "oauth2_service_account");
        assert_eq!(
            m365,
            Route::Skip {
                table: Some(CredentialTable::OauthCredentials)
            }
        );
        assert_eq!(
            google,
            Route::Skip {
                table: Some(CredentialTable::OauthCredentials)
            }
        );
        assert_ne!(
            credential_table(m365),
            Some(CredentialTable::ServiceCredentials)
        );
    }

    #[test]
    fn unknown_provider_skips_without_a_table() {
        assert_eq!(
            route("plesk", "api_token"),
            Route::Skip { table: None }
        );
        assert_eq!(
            route("cpanel", "oauth2_client_credentials"),
            Route::Skip { table: None }
        );
    }

    fn credential_table(route: Route) -> Option<CredentialTable> {
        match route {
            Route::V1 { table } => Some(table),
            Route::Skip { table } => table,
        }
    }
}
