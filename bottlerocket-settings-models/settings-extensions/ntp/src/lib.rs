//! The ntp settings can be used to specify time servers with which to synchronize the instance's
//! clock.
use bottlerocket_model_derive::model;
use bottlerocket_modeled_types::{SingleLineString, Url};
use bottlerocket_settings_sdk::{GenerateResult, LinearlyMigrateable, NoMigration, SettingsModel};
use serde::{Deserialize, Serialize};
use snafu::{ensure, ResultExt};
use std::convert::Infallible;

#[model(impl_default = true)]
pub struct NtpSettingsV1 {
    /// Time servers to sync with. See `NtpTimeServers` for the accepted forms.
    time_servers: NtpTimeServers,
    /// Options that apply to every time server.
    options: Vec<SingleLineString>,
}

type Result<T> = std::result::Result<T, Infallible>;

impl SettingsModel for NtpSettingsV1 {
    /// the `model` macro makes every field of the `NtpSettingsV1` struct an `Option`, so we can use
    /// the type as its own `PartialKind`.
    type PartialKind = Self;
    type ErrorKind = Infallible;

    fn get_version() -> &'static str {
        "v1"
    }

    fn set(_current_value: Option<Self>, _target: Self) -> Result<()> {
        // Anything that parses as one of the supported time-server forms is valid.
        Ok(())
    }

    fn generate(
        existing_partial: Option<Self::PartialKind>,
        _dependent_settings: Option<serde_json::Value>,
    ) -> Result<GenerateResult<Self::PartialKind, Self>> {
        Ok(GenerateResult::Complete(
            existing_partial.unwrap_or_default(),
        ))
    }

    fn validate(_value: Self, _validated_settings: Option<serde_json::Value>) -> Result<()> {
        // Anything that parses as one of the supported time-server forms is valid.
        Ok(())
    }
}

impl LinearlyMigrateable for NtpSettingsV1 {
    type ForwardMigrationTarget = NoMigration;
    type BackwardMigrationTarget = NoMigration;

    fn migrate_forward(&self) -> Result<Self::ForwardMigrationTarget> {
        NoMigration::no_defined_migration()
    }

    fn migrate_backward(&self) -> Result<Self::BackwardMigrationTarget> {
        NoMigration::no_defined_migration()
    }
}

/// Whether a time server is a single server (`server`) or a DNS name that can
/// resolve to several servers (`pool`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum NtpServerClass {
    #[default]
    Server,
    Pool,
}

/// A single time server. `options` apply to this server only, after the
/// shared `settings.ntp.options`, for example `["iburst", "minpoll 4"]`.
#[model(impl_default = true)]
pub struct NtpTimeServer {
    address: Url,
    class: NtpServerClass,
    options: Vec<SingleLineString>,
}

impl TryFrom<serde_json::Value> for NtpTimeServer {
    type Error = error::Error;

    fn try_from(value: serde_json::Value) -> std::result::Result<Self, Self::Error> {
        let server: NtpTimeServer =
            serde_json::from_value(value).context(error::InvalidServerSnafu)?;
        ensure!(server.address.is_some(), error::MissingAddressSnafu);
        Ok(server)
    }
}

pub mod error {
    use snafu::Snafu;

    /// Errors from parsing the accepted `time-servers` representations.
    #[derive(Debug, Snafu)]
    #[snafu(visibility(pub(super)))]
    pub enum Error {
        #[snafu(display(
            "time-servers must be a list of URLs or a list of server objects, got {kind}"
        ))]
        WrongType { kind: String },

        #[snafu(display("invalid time-servers URL list: {source}"))]
        InvalidUrlList { source: serde_json::Error },

        #[snafu(display("time-servers list mixes URL strings and server objects"))]
        MixedList,

        #[snafu(display("invalid time server: {source}"))]
        InvalidServer { source: serde_json::Error },

        #[snafu(display("time server is missing address"))]
        MissingAddress,

        #[snafu(display("time-servers entry at index {index} is invalid: {source}"))]
        InvalidServerEntry {
            index: usize,
            #[snafu(source(from(Error, Box::new)))]
            source: Box<Error>,
        },
    }
}

/// The `time-servers` value accepts a list of URLs or a list of server
/// objects. Both forms use the same datastore key.
///
/// Deserialization selects the form from the JSON value type, validates its
/// contents, and reports a type-specific error for unsupported values.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "serde_json::Value", into = "serde_json::Value")]
pub enum NtpTimeServers {
    /// A list of server URLs.
    Urls(Vec<Url>),
    /// A list of server objects, each with its own address, class and options.
    Objects(Vec<NtpTimeServer>),
}

impl TryFrom<serde_json::Value> for NtpTimeServers {
    type Error = error::Error;

    fn try_from(value: serde_json::Value) -> std::result::Result<Self, Self::Error> {
        match value {
            serde_json::Value::Array(items) => {
                let has_strings = items.iter().any(serde_json::Value::is_string);
                let has_objects = items.iter().any(serde_json::Value::is_object);
                ensure!(!(has_strings && has_objects), error::MixedListSnafu);
                if has_objects {
                    let list = items
                        .into_iter()
                        .enumerate()
                        .map(|(index, item)| {
                            NtpTimeServer::try_from(item)
                                .context(error::InvalidServerEntrySnafu { index })
                        })
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    Ok(NtpTimeServers::Objects(list))
                } else {
                    let list = serde_json::from_value(serde_json::Value::Array(items))
                        .context(error::InvalidUrlListSnafu)?;
                    Ok(NtpTimeServers::Urls(list))
                }
            }
            other => error::WrongTypeSnafu {
                kind: json_kind(&other).to_string(),
            }
            .fail(),
        }
    }
}

impl From<NtpTimeServers> for serde_json::Value {
    fn from(servers: NtpTimeServers) -> Self {
        // Every variant contains values that can be represented as JSON.
        let result = match servers {
            NtpTimeServers::Urls(list) => serde_json::to_value(list),
            NtpTimeServers::Objects(list) => serde_json::to_value(list),
        };
        result.expect("NtpTimeServers always serializes to JSON")
    }
}

/// A human-readable name for a JSON value's type, for error messages.
fn json_kind(value: &serde_json::Value) -> &'static str {
    match value {
        serde_json::Value::Null => "null",
        serde_json::Value::Bool(_) => "a boolean",
        serde_json::Value::Number(_) => "a number",
        serde_json::Value::String(_) => "a string",
        serde_json::Value::Array(_) => "a list",
        serde_json::Value::Object(_) => "a map",
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn parse_err(json: &str) -> String {
        serde_json::from_str::<NtpTimeServers>(json)
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn test_generate_ntp_settings() {
        assert_eq!(
            NtpSettingsV1::generate(None, None),
            Ok(GenerateResult::Complete(NtpSettingsV1 {
                time_servers: None,
                options: None,
            }))
        )
    }

    #[test]
    fn test_serde_url_list() {
        // Url stores input verbatim; serialization must round-trip byte-for-byte.
        let test_json = r#"{"time-servers":["https://example.net","http://www.example.com"],"options":["minpoll","1","maxpoll","2"]}"#;

        let ntp: NtpSettingsV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(
            ntp.time_servers.clone().unwrap(),
            NtpTimeServers::Urls(vec![
                Url::try_from("https://example.net").unwrap(),
                Url::try_from("http://www.example.com").unwrap(),
            ])
        );
        assert_eq!(
            ntp.options.clone().unwrap(),
            vec![
                SingleLineString::try_from("minpoll").unwrap(),
                SingleLineString::try_from("1").unwrap(),
                SingleLineString::try_from("maxpoll").unwrap(),
                SingleLineString::try_from("2").unwrap(),
            ]
        );
        assert_eq!(serde_json::to_string(&ntp).unwrap(), test_json);
    }

    #[test]
    fn test_serde_server_list() {
        let test_json = r#"{"time-servers":[{"address":"169.254.169.123","class":"server","options":["prefer","minpoll 4","maxpoll 4"]},{"address":"time.aws.com","class":"pool"}],"options":["iburst"]}"#;

        let ntp: NtpSettingsV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(
            ntp.time_servers.clone().unwrap(),
            NtpTimeServers::Objects(vec![
                NtpTimeServer {
                    address: Some(Url::try_from("169.254.169.123").unwrap()),
                    class: Some(NtpServerClass::Server),
                    options: Some(vec![
                        SingleLineString::try_from("prefer").unwrap(),
                        SingleLineString::try_from("minpoll 4").unwrap(),
                        SingleLineString::try_from("maxpoll 4").unwrap(),
                    ]),
                },
                NtpTimeServer {
                    address: Some(Url::try_from("time.aws.com").unwrap()),
                    class: Some(NtpServerClass::Pool),
                    options: None,
                },
            ])
        );
        assert_eq!(
            ntp.options.clone().unwrap(),
            vec![SingleLineString::try_from("iburst").unwrap()]
        );
        assert_eq!(serde_json::to_string(&ntp).unwrap(), test_json);
    }

    #[test]
    fn test_empty_list_is_url_list() {
        let parsed: NtpTimeServers = serde_json::from_str("[]").unwrap();
        assert_eq!(parsed, NtpTimeServers::Urls(vec![]));
        assert_eq!(serde_json::to_string(&parsed).unwrap(), "[]");
    }

    #[test]
    fn test_rejects_mixed_list() {
        for json in [
            r#"["time.aws.com",{"address":"169.254.169.123"}]"#,
            r#"[{"address":"169.254.169.123"},"time.aws.com"]"#,
        ] {
            let err = parse_err(json);
            assert!(err.contains("mixes"), "unexpected error for {json}: {err}");
        }
    }

    #[test]
    fn test_rejects_wrong_type() {
        for json in [
            r#""time.aws.com""#,
            "1",
            "null",
            r#"{"link-local":{"address":"169.254.169.123"}}"#,
        ] {
            let err = parse_err(json);
            assert!(
                err.contains("list of URLs or a list of server objects"),
                "unexpected error for {json}: {err}"
            );
        }
    }

    #[test]
    fn test_rejects_bad_url_in_list() {
        assert!(serde_json::from_str::<NtpTimeServers>(r#"["not a url with spaces"]"#).is_err());
    }

    #[test]
    fn test_rejects_bad_server_entries() {
        assert!(parse_err(r#"[{"class":"pool"}]"#).contains("missing address"));
        assert!(parse_err(r#"[{"address":"x"},{"class":"pool"}]"#).contains("index 1"));
        for json in [
            r#"[{"address":"a b c"}]"#,
            r#"[{"address":"x","class":"bogus"}]"#,
            r#"[{"address":"x","directive":"pool"}]"#,
            r#"[{"address":"x"},1]"#,
        ] {
            assert!(
                serde_json::from_str::<NtpTimeServers>(json).is_err(),
                "expected {json} to be rejected"
            );
        }
    }

    #[test]
    fn test_rejects_control_chars_in_options() {
        for json in [
            r#"{"options":["iburst\nserver example.com"]}"#,
            r#"{"time-servers":[{"address":"example.com","options":["iburst\npool example.com"]}]}"#,
        ] {
            assert!(
                serde_json::from_str::<NtpSettingsV1>(json).is_err(),
                "control characters should be rejected: {json}"
            );
        }
    }

    #[test]
    fn test_user_data_arrays_of_tables_parse_as_server_lists() {
        #[derive(Deserialize)]
        struct UserData {
            settings: Settings,
        }
        #[derive(Deserialize)]
        struct Settings {
            ntp: NtpSettingsV1,
        }
        let input = r#"
            [settings.ntp]
            options = ["iburst"]

            [[settings.ntp.time-servers]]
            address = "169.254.169.123"
            class = "server"
            options = ["prefer", "minpoll 4", "maxpoll 4"]

            [[settings.ntp.time-servers]]
            address = "time.aws.com"
            class = "pool"
        "#;
        let data: UserData = toml::from_str(input).unwrap();
        assert_eq!(
            serde_json::to_value(data.settings.ntp).unwrap(),
            serde_json::json!({
                "time-servers": [
                    {"address": "169.254.169.123", "class": "server",
                     "options": ["prefer", "minpoll 4", "maxpoll 4"]},
                    {"address": "time.aws.com", "class": "pool"}
                ],
                "options": ["iburst"]
            })
        );
    }
}
