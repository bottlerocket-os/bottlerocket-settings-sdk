//! Settings for kubelet DRA (Dynamic Resource Allocation) drivers.
//!
//! Parallels `kubelet-device-plugins`: a per-vendor subtree of settings for the
//! DRA drivers that run on the node. The NVIDIA GPU DRA driver
//! (`gpu-kubelet-plugin`) is modeled via `settings.kubelet-dra-drivers.nvidia`,
//! and the network DRA driver (DRANET) via `settings.kubelet-dra-drivers.net`.
//!
//! Two models back the same `settings.kubelet-dra-drivers` key. A variant's
//! settings plugin picks one:
//! - `KubeletDraDriversV1` models both drivers, for variants that ship the
//!   NVIDIA GPU DRA driver.
//! - `KubeletDraDriversNonNvidiaV1` models only `net`, for variants without the
//!   NVIDIA GPU DRA driver, so they reject `settings.kubelet-dra-drivers.nvidia`.
//!
//! Both use the same `NetDraDriverSettings`, so `net` is identical in each.
use bottlerocket_model_derive::model;
use bottlerocket_modeled_types::DranetAdvertisedDevices;
use bottlerocket_settings_sdk::{GenerateResult, SettingsModel};
use std::convert::Infallible;
use std::net::SocketAddr;

/// Settings for the NVIDIA GPU DRA driver. `enabled` toggles the
/// `nvidia-dra-driver-gpu` host service (opt-in; unset is treated as disabled).
/// Nested so future DRA configuration can be added as sibling fields.
#[model(impl_default = true)]
pub struct NvidiaDraDriverSettings {
    enabled: bool,
}

/// Settings for the network DRA driver (DRANET). `enabled` toggles the `dranet`
/// host service (unset is treated as enabled). `bind_address` is the IP address
/// and port of the driver's metrics and healthz server.
/// `advertised_devices` selects which network devices the node advertises as
/// allocatable, and the host maps the choice to the driver's device filter.
#[model(impl_default = true)]
pub struct NetDraDriverSettings {
    enabled: bool,
    bind_address: SocketAddr,
    advertised_devices: DranetAdvertisedDevices,
}

/// KubeletDraDriversV1 holds per-vendor DRA driver settings.
#[model(impl_default = true)]
pub struct KubeletDraDriversV1 {
    nvidia: NvidiaDraDriverSettings,
    net: NetDraDriverSettings,
}

/// KubeletDraDriversNonNvidiaV1 holds the DRA driver settings for variants that
/// do not ship the NVIDIA GPU DRA driver. It is served at the same key as
/// `KubeletDraDriversV1` and models only the network DRA driver.
#[model(impl_default = true)]
pub struct KubeletDraDriversNonNvidiaV1 {
    net: NetDraDriverSettings,
}

type Result<T> = std::result::Result<T, Infallible>;

impl SettingsModel for KubeletDraDriversV1 {
    type PartialKind = Self;
    type ErrorKind = Infallible;

    fn get_version() -> &'static str {
        "v1"
    }

    fn set(_current_value: Option<Self>, _target: Self) -> Result<()> {
        // Set anything that can be parsed as KubeletDraDriversV1.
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
        // KubeletDraDriversV1 is validated during deserialization.
        Ok(())
    }
}

impl SettingsModel for KubeletDraDriversNonNvidiaV1 {
    type PartialKind = Self;
    type ErrorKind = Infallible;

    fn get_version() -> &'static str {
        "v1"
    }

    fn set(_current_value: Option<Self>, _target: Self) -> Result<()> {
        // Set anything that can be parsed as KubeletDraDriversNonNvidiaV1.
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
        // KubeletDraDriversNonNvidiaV1 is validated during deserialization.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_default() {
        assert_eq!(
            KubeletDraDriversV1::generate(None, None).unwrap(),
            GenerateResult::Complete(KubeletDraDriversV1 {
                nvidia: None,
                net: None,
            })
        )
    }

    #[test]
    fn test_serde_nvidia_enabled() {
        let test_json = r#"{"nvidia":{"enabled":true}}"#;
        let settings: KubeletDraDriversV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(
            settings,
            KubeletDraDriversV1 {
                nvidia: Some(NvidiaDraDriverSettings {
                    enabled: Some(true),
                }),
                net: None,
            }
        );
        assert_eq!(serde_json::to_string(&settings).unwrap(), test_json);
    }

    #[test]
    fn test_serde_net_settings() {
        let test_json = r#"{"net":{"enabled":true,"bind-address":"127.0.0.1:9177","advertised-devices":"efa"}}"#;
        let settings: KubeletDraDriversV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(
            settings,
            KubeletDraDriversV1 {
                nvidia: None,
                net: Some(NetDraDriverSettings {
                    enabled: Some(true),
                    bind_address: Some("127.0.0.1:9177".parse().unwrap()),
                    advertised_devices: Some(DranetAdvertisedDevices::Efa),
                }),
            }
        );
        assert_eq!(serde_json::to_string(&settings).unwrap(), test_json);
    }

    #[test]
    fn test_serde_net_rejects_unknown_advertised_devices() {
        for test_json in [
            r#"{"net":{"advertised-devices":"all"}}"#,
            r#"{"net":{"advertised-devices":"ena"}}"#,
        ] {
            assert!(serde_json::from_str::<KubeletDraDriversV1>(test_json).is_err());
        }
    }

    #[test]
    fn test_serde_net_rejects_bad_bind_address() {
        for test_json in [
            r#"{"net":{"bind-address":"one\ntwo"}}"#,
            r#"{"net":{"bind-address":"9177"}}"#,
            r#"{"net":{"bind-address":" 127.0.0.1:9177"}}"#,
            r#"{"net":{"bind-address":"localhost:9177"}}"#,
        ] {
            assert!(serde_json::from_str::<KubeletDraDriversV1>(test_json).is_err());
        }
    }

    #[test]
    fn test_serde_both_vendors() {
        let test_json = r#"{"nvidia":{"enabled":true},"net":{"enabled":true}}"#;
        let settings: KubeletDraDriversV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(settings.nvidia.unwrap().enabled, Some(true));
        assert_eq!(settings.net.unwrap().enabled, Some(true));
    }

    #[test]
    fn test_serde_empty() {
        let test_json = r#"{}"#;
        let settings: KubeletDraDriversV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(
            settings,
            KubeletDraDriversV1 {
                nvidia: None,
                net: None,
            }
        );
    }

    #[test]
    fn test_non_nvidia_generate_default() {
        assert_eq!(
            KubeletDraDriversNonNvidiaV1::generate(None, None).unwrap(),
            GenerateResult::Complete(KubeletDraDriversNonNvidiaV1 { net: None })
        );
    }

    #[test]
    fn test_non_nvidia_serde_net_settings() {
        let test_json = r#"{"net":{"enabled":true,"bind-address":"127.0.0.1:9177","advertised-devices":"efa"}}"#;
        let settings: KubeletDraDriversNonNvidiaV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(
            settings,
            KubeletDraDriversNonNvidiaV1 {
                net: Some(NetDraDriverSettings {
                    enabled: Some(true),
                    bind_address: Some("127.0.0.1:9177".parse().unwrap()),
                    advertised_devices: Some(DranetAdvertisedDevices::Efa),
                }),
            }
        );
        assert_eq!(serde_json::to_string(&settings).unwrap(), test_json);
    }

    #[test]
    fn test_non_nvidia_rejects_nvidia() {
        for test_json in [
            r#"{"nvidia":{"enabled":true}}"#,
            r#"{"nvidia":{"enabled":false},"net":{"enabled":true}}"#,
        ] {
            assert!(serde_json::from_str::<KubeletDraDriversNonNvidiaV1>(test_json).is_err());
        }
    }

    #[test]
    fn test_non_nvidia_rejects_what_v1_rejects() {
        for test_json in [
            r#"{"net":{"advertised-devices":"all"}}"#,
            r#"{"net":{"bind-address":"localhost:9177"}}"#,
        ] {
            assert!(serde_json::from_str::<KubeletDraDriversNonNvidiaV1>(test_json).is_err());
        }
    }

    #[test]
    fn test_non_nvidia_and_v1_agree_on_net() {
        // The same net settings must round-trip identically through both models.
        let test_json = r#"{"net":{"enabled":false,"bind-address":"127.0.0.1:9177","advertised-devices":"efa"}}"#;
        let non_nvidia: KubeletDraDriversNonNvidiaV1 = serde_json::from_str(test_json).unwrap();
        let v1: KubeletDraDriversV1 = serde_json::from_str(test_json).unwrap();
        assert_eq!(non_nvidia.net, v1.net);
        assert_eq!(
            serde_json::to_string(&non_nvidia).unwrap(),
            serde_json::to_string(&v1).unwrap()
        );
    }
}
