//! Modeled types for creating Kubernetes settings.
use bottlerocket_model_derive::model;
use bottlerocket_modeled_types::{
    CpuManagerPolicy, CredentialProvider, DNSDomain, Identifier, IntegerPercent, KernelCpuSetValue,
    KubernetesAuthenticationMode, KubernetesBootstrapToken, KubernetesCPUManagerPolicyOption,
    KubernetesCloudProvider, KubernetesClusterDnsIp, KubernetesClusterName,
    KubernetesDefaultPodSysctlsKey, KubernetesDurationValue, KubernetesEvictionKey,
    KubernetesHostnameOverrideSource, KubernetesIdsPerPodValue, KubernetesLabelKey,
    KubernetesLabelValue, KubernetesMemoryManagerPolicy, KubernetesMemoryReservation,
    KubernetesMemoryReservationPolicy, KubernetesMemorySwapBehavior,
    KubernetesMemoryThrottlingFactor, KubernetesQuantityValue, KubernetesReservedResourceKey,
    KubernetesTaintValue, KubernetesThresholdValue, KubernetesTopologyManagerPolicyOptions,
    NonNegativeInteger, SingleLineString, TopologyManagerPolicy, TopologyManagerScope, Url,
    ValidBase64, ValidLinuxHostname,
};
use bottlerocket_settings_sdk::{GenerateResult, SettingsModel};

use self::de::deserialize_node_taints;
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::IpAddr;

mod de;

// Kubernetes static pod manifest settings
#[model]
pub struct StaticPod {
    enabled: bool,
    manifest: ValidBase64,
}

#[model(impl_default = true)]
pub struct KubernetesSettingsV1 {
    // Settings that must be specified via user data or through API requests.  Not all settings are
    // useful for all modes. For example, in standalone mode the user does not need to specify any
    // cluster information, and the bootstrap token is only needed for TLS authentication mode.
    cluster_name: KubernetesClusterName,
    cluster_certificate: ValidBase64,
    api_server: Url,
    node_labels: HashMap<KubernetesLabelKey, KubernetesLabelValue>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_node_taints"
    )]
    node_taints: HashMap<KubernetesLabelKey, Vec<KubernetesTaintValue>>,
    static_pods: HashMap<Identifier, StaticPod>,
    authentication_mode: KubernetesAuthenticationMode,
    bootstrap_token: KubernetesBootstrapToken,
    standalone_mode: bool,
    eviction_hard: HashMap<KubernetesEvictionKey, KubernetesThresholdValue>,
    merge_default_eviction_settings: bool,
    eviction_soft: HashMap<KubernetesEvictionKey, KubernetesThresholdValue>,
    eviction_soft_grace_period: HashMap<KubernetesEvictionKey, KubernetesDurationValue>,
    eviction_max_pod_grace_period: NonNegativeInteger,
    kube_reserved: HashMap<KubernetesReservedResourceKey, KubernetesQuantityValue>,
    system_reserved: HashMap<KubernetesReservedResourceKey, KubernetesQuantityValue>,
    allowed_unsafe_sysctls: Vec<SingleLineString>,
    default_pod_sysctls: HashMap<KubernetesDefaultPodSysctlsKey, SingleLineString>,
    server_tls_bootstrap: bool,
    cloud_provider: KubernetesCloudProvider,
    registry_qps: i32,
    registry_burst: i32,
    event_qps: i32,
    event_burst: i32,
    kube_api_qps: i32,
    kube_api_burst: i32,
    container_log_max_size: KubernetesQuantityValue,
    container_log_max_files: i32,
    container_log_max_workers: i32,
    container_log_monitor_interval: KubernetesDurationValue,
    cpu_cfs_quota_enforced: bool,
    cpu_manager_policy: CpuManagerPolicy,
    cpu_manager_reconcile_period: KubernetesDurationValue,
    cpu_manager_policy_options: Vec<KubernetesCPUManagerPolicyOption>,
    topology_manager_scope: TopologyManagerScope,
    topology_manager_policy: TopologyManagerPolicy,
    topology_manager_policy_options: KubernetesTopologyManagerPolicyOptions,
    pod_pids_limit: i64,
    image_gc_high_threshold_percent: IntegerPercent,
    image_gc_low_threshold_percent: IntegerPercent,
    image_minimum_gc_age: KubernetesDurationValue,
    image_maximum_gc_age: KubernetesDurationValue,
    provider_id: Url,
    log_level: u8,
    credential_providers: HashMap<Identifier, CredentialProvider>,
    server_certificate: ValidBase64,
    server_key: ValidBase64,
    shutdown_grace_period: KubernetesDurationValue,
    shutdown_grace_period_for_critical_pods: KubernetesDurationValue,
    memory_manager_reserved_memory: HashMap<Identifier, KubernetesMemoryReservation>,
    memory_manager_policy: KubernetesMemoryManagerPolicy,
    memory_reservation_policy: KubernetesMemoryReservationPolicy,
    memory_throttling_factor: KubernetesMemoryThrottlingFactor,
    reserved_cpus: KernelCpuSetValue,
    memory_swap_behavior: KubernetesMemorySwapBehavior,
    hostname_override_source: KubernetesHostnameOverrideSource,
    seccomp_default: bool,
    device_ownership_from_security_context: bool,
    single_process_oom_kill: bool,
    static_pods_enabled: bool,
    max_pods: u32,
    cluster_dns_ip: KubernetesClusterDnsIp,
    cluster_domain: DNSDomain,
    node_ip: IpAddr,
    pod_infra_container_image: SingleLineString,
    hostname_override: ValidLinuxHostname,
    ids_per_pod: KubernetesIdsPerPodValue,
    max_parallel_image_pulls: i32,
    container_runtime_endpoint: Url,
}

type Result<T> = std::result::Result<T, Infallible>;

impl SettingsModel for KubernetesSettingsV1 {
    type PartialKind = Self;
    type ErrorKind = Infallible;

    fn get_version() -> &'static str {
        "v1"
    }

    fn set(_current_value: Option<Self>, _target: Self) -> Result<()> {
        // allow anything that parses as MetricsSettingsV1
        Ok(())
    }

    fn generate(
        existing_partial: Option<Self::PartialKind>,
        _dependent_settings: Option<serde_json::Value>,
    ) -> Result<GenerateResult<Self::PartialKind, Self>> {
        // TODO this should eventually replace `pluto`
        Ok(GenerateResult::Complete(
            existing_partial.unwrap_or_default(),
        ))
    }

    fn validate(_value: Self, _validated_settings: Option<serde_json::Value>) -> Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use bottlerocket_modeled_types::KubernetesHostnameOverrideSource;

    #[test]
    fn test_generate_kubernetes() {
        let generated = KubernetesSettingsV1::generate(None, None).unwrap();

        assert_eq!(
            generated,
            GenerateResult::Complete(KubernetesSettingsV1 {
                cluster_name: None,
                cluster_certificate: None,
                api_server: None,
                node_labels: None,
                node_taints: None,
                static_pods: None,
                authentication_mode: None,
                bootstrap_token: None,
                standalone_mode: None,
                eviction_hard: None,
                merge_default_eviction_settings: None,
                eviction_soft: None,
                eviction_soft_grace_period: None,
                eviction_max_pod_grace_period: None,
                kube_reserved: None,
                system_reserved: None,
                allowed_unsafe_sysctls: None,
                default_pod_sysctls: None,
                server_tls_bootstrap: None,
                cloud_provider: None,
                registry_qps: None,
                registry_burst: None,
                event_qps: None,
                event_burst: None,
                kube_api_qps: None,
                kube_api_burst: None,
                container_log_max_size: None,
                container_log_max_files: None,
                container_log_max_workers: None,
                container_log_monitor_interval: None,
                cpu_cfs_quota_enforced: None,
                cpu_manager_policy: None,
                cpu_manager_reconcile_period: None,
                cpu_manager_policy_options: None,
                topology_manager_scope: None,
                topology_manager_policy: None,
                topology_manager_policy_options: None,
                pod_pids_limit: None,
                image_gc_high_threshold_percent: None,
                image_gc_low_threshold_percent: None,
                image_maximum_gc_age: None,
                image_minimum_gc_age: None,
                provider_id: None,
                log_level: None,
                credential_providers: None,
                server_certificate: None,
                server_key: None,
                shutdown_grace_period: None,
                shutdown_grace_period_for_critical_pods: None,
                memory_manager_reserved_memory: None,
                memory_manager_policy: None,
                memory_reservation_policy: None,
                memory_throttling_factor: None,
                reserved_cpus: None,
                memory_swap_behavior: None,
                max_pods: None,
                cluster_dns_ip: None,
                cluster_domain: None,
                node_ip: None,
                pod_infra_container_image: None,
                hostname_override: None,
                hostname_override_source: None,
                seccomp_default: None,
                device_ownership_from_security_context: None,
                single_process_oom_kill: None,
                static_pods_enabled: None,
                ids_per_pod: None,
                max_parallel_image_pulls: None,
                container_runtime_endpoint: None,
            })
        );
    }

    #[test]
    fn test_serde_kubernetes() {
        let test_json = r#"{
            "cluster-name": "my-cluster",
            "api-server": "https://example.com",
            "hostname-override-source": "private-dns-name"
        }"#;

        let kubernetes: KubernetesSettingsV1 = serde_json::from_str(test_json).unwrap();

        assert_eq!(
            kubernetes,
            KubernetesSettingsV1 {
                cluster_name: Some("my-cluster".try_into().unwrap()),
                api_server: Some("https://example.com".try_into().unwrap()),
                hostname_override_source: Some(KubernetesHostnameOverrideSource::PrivateDNSName),
                ..Default::default()
            }
        );
    }

    #[test]
    fn test_serde_container_runtime_endpoint() {
        // Backwards compatible: existing user-data that omits the field
        // deserializes fine and the field reads back as None.
        let without: KubernetesSettingsV1 =
            serde_json::from_str(r#"{"cluster-name": "my-cluster"}"#).unwrap();
        assert!(without.container_runtime_endpoint.is_none());

        // Unix-socket URIs parse and round-trip losslessly, which is
        // the intended shape for a CRI endpoint override.
        let with: KubernetesSettingsV1 = serde_json::from_str(
            r#"{"container-runtime-endpoint": "unix:///run/containerd/containerd.sock"}"#,
        )
        .unwrap();
        assert_eq!(
            with.container_runtime_endpoint,
            Some("unix:///run/containerd/containerd.sock".try_into().unwrap())
        );
    }

    #[test]
    fn test_merge_default_eviction_settings_is_optional() {
        let settings: KubernetesSettingsV1 = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.merge_default_eviction_settings, None);
        assert!(serde_json::to_value(settings)
            .unwrap()
            .get("merge-default-eviction-settings")
            .is_none());
    }

    #[test]
    fn test_merge_default_eviction_settings_round_trip() {
        for enabled in [true, false] {
            let input = serde_json::json!({
                "merge-default-eviction-settings": enabled,
                "eviction-hard": {"memory.available": "600Mi"},
                "memory-swap-behavior": "LimitedSwap"
            });
            let settings: KubernetesSettingsV1 = serde_json::from_value(input.clone()).unwrap();
            assert_eq!(settings.merge_default_eviction_settings, Some(enabled));
            assert_eq!(
                settings.memory_swap_behavior,
                Some(KubernetesMemorySwapBehavior::LimitedSwap)
            );
            assert_eq!(serde_json::to_value(settings).unwrap(), input);
        }
    }

    #[test]
    fn test_merge_default_eviction_settings_rejects_non_boolean() {
        for value in [
            serde_json::json!("true"),
            serde_json::json!(1),
            serde_json::json!([]),
            serde_json::json!({}),
        ] {
            let input = serde_json::json!({"merge-default-eviction-settings": value});
            assert!(serde_json::from_value::<KubernetesSettingsV1>(input).is_err());
        }
    }

    #[test]
    fn test_serde_memory_qos() {
        let without: KubernetesSettingsV1 =
            serde_json::from_str(r#"{"cluster-name": "my-cluster"}"#).unwrap();
        assert!(without.memory_reservation_policy.is_none());
        assert!(without.memory_throttling_factor.is_none());

        let with: KubernetesSettingsV1 = serde_json::from_str(
            r#"{
                "memory-reservation-policy": "TieredReservation",
                "memory-throttling-factor": 0.8
            }"#,
        )
        .unwrap();
        assert_eq!(
            with.memory_reservation_policy,
            Some(KubernetesMemoryReservationPolicy::TieredReservation)
        );
        assert_eq!(
            with.memory_throttling_factor,
            Some(KubernetesMemoryThrottlingFactor::try_from(0.8).unwrap())
        );

        let serialized = serde_json::to_value(with).unwrap();
        assert_eq!(
            serialized
                .get("memory-reservation-policy")
                .and_then(serde_json::Value::as_str),
            Some("TieredReservation")
        );
        assert_eq!(
            serialized
                .get("memory-throttling-factor")
                .and_then(serde_json::Value::as_f64),
            Some(0.8)
        );
    }

    #[test]
    fn test_serde_memory_qos_rejects_invalid_values() {
        for invalid in [
            r#"{"memory-reservation-policy": "Static"}"#,
            r#"{"memory-throttling-factor": 0}"#,
            r#"{"memory-throttling-factor": 1.1}"#,
            r#"{"memory-throttling-factor": "0.8"}"#,
        ] {
            assert!(serde_json::from_str::<KubernetesSettingsV1>(invalid).is_err());
        }
    }

    #[test]
    fn test_serde_default_pod_sysctls() {
        // Opt-in: omitted field reads back as None and is not serialized.
        let without: KubernetesSettingsV1 =
            serde_json::from_str(r#"{"cluster-name": "my-cluster"}"#).unwrap();
        assert!(without.default_pod_sysctls.is_none());
        assert!(serde_json::to_value(without)
            .unwrap()
            .get("default-pod-sysctls")
            .is_none());

        // Dotted keys stay a single map key; values may contain spaces.
        let input = serde_json::json!({
            "default-pod-sysctls": {
                "net.ipv4.ip_local_port_range": "1024 65000",
                "net.core.somaxconn": "4096",
                "kernel.shm_rmid_forced": "1",
                "kernel.sem": "250 32000 100 128"
            }
        });
        let with: KubernetesSettingsV1 = serde_json::from_value(input.clone()).unwrap();
        let sysctls = with.default_pod_sysctls.as_ref().unwrap();
        assert_eq!(sysctls.len(), 4);
        assert_eq!(
            sysctls
                .get(
                    &KubernetesDefaultPodSysctlsKey::try_from("net.ipv4.ip_local_port_range")
                        .unwrap()
                )
                .map(|v| v.as_ref()),
            Some("1024 65000")
        );
        assert_eq!(serde_json::to_value(with).unwrap(), input);
    }

    #[test]
    fn test_serde_default_pod_sysctls_rejects_invalid() {
        for invalid in [
            // Slash separators are not supported
            serde_json::json!({"net/core/somaxconn": "4096"}),
            // Key format
            serde_json::json!({"../net.core.somaxconn": "4096"}),
            serde_json::json!({".net.core.somaxconn": "4096"}),
            serde_json::json!({"net.core.somaxconn!": "4096"}),
            serde_json::json!({"net core somaxconn": "4096"}),
            serde_json::json!({"": "4096"}),
            serde_json::json!({"net.core.somaxconn.": "4096"}),
            serde_json::json!({"Net.core.somaxconn": "4096"}),
            serde_json::json!({"net.core.somaxconn ": "4096"}),
            // Values must be single-line strings
            serde_json::json!({"net.core.somaxconn": "4096\n1"}),
            serde_json::json!({"net.core.somaxconn": "4096\r"}),
            serde_json::json!({"net.core.somaxconn": 4096}),
            // Must be a map
            serde_json::json!(["net.core.somaxconn"]),
        ] {
            let input = serde_json::json!({"default-pod-sysctls": invalid});
            assert!(
                serde_json::from_value::<KubernetesSettingsV1>(input.clone()).is_err(),
                "{input} should be rejected"
            );
        }
    }
}
