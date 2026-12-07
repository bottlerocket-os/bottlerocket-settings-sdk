use super::error;
use bottlerocket_scalar::traits::{Scalar as _, Validate};
use bottlerocket_scalar::ValidationError;
use bottlerocket_scalar_derive::Scalar;
use bottlerocket_string_impls_for::string_impls_for;
use bounded_integer::BoundedI32;
use lazy_static::lazy_static;
use regex::Regex;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
// Just need serde's Error in scope to get its trait methods
use bottlerocket_model_derive::model;
use serde::de::Error as _;
use serde_json::Value;
use snafu::{ensure, OptionExt, ResultExt};
use std::collections::{BTreeSet, HashMap};
use std::convert::TryFrom;
use std::fmt::{self, Display, Formatter};
use std::net::IpAddr;
use std::num::NonZeroU64;

use crate::SingleLineString;

// Declare constant values usable by any type
const IMAGE_GC_THRESHOLD_MAX: i32 = 100;
const IMAGE_GC_THRESHOLD_MIN: i32 = 0;

// Define the bounds for the `time-slicing.replicas` field
const TIME_SLICING_REPLICAS_MIN: i32 = 2;
const TIME_SLICING_REPLICAS_MAX: i32 = i32::MAX;
// Define the bounds for the `mps.replicas` field
const MPS_REPLICAS_MIN: i32 = 2;
// 48 is the current max supported on Volta and later cards
const MPS_REPLICAS_MAX: i32 = 48;

/// KubernetesName represents a string that contains a valid Kubernetes resource name.  It stores
/// the original string and makes it accessible through standard traits.
// https://kubernetes.io/docs/concepts/overview/working-with-objects/names/#names
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesName {
    inner: String,
}

lazy_static! {
    pub(crate) static ref KUBERNETES_NAME: Regex = Regex::new(r"^[0-9a-z.-]{1,253}$").unwrap();
}

impl TryFrom<&str> for KubernetesName {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesName")?;
        ensure!(
            KUBERNETES_NAME.is_match(input),
            error::PatternSnafu {
                thing: "Kubernetes name",
                pattern: KUBERNETES_NAME.clone(),
                input
            }
        );
        Ok(KubernetesName {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesName, "KubernetesName");

#[cfg(test)]
mod test_kubernetes_name {
    use super::KubernetesName;
    use std::convert::TryFrom;

    #[test]
    fn good_names() {
        for ok in &["howdy", "42", "18-eighteen."] {
            KubernetesName::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_names() {
        for err in &["", "HOWDY", "@", "hi/there", &"a".repeat(254)] {
            KubernetesName::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesLabelKey represents a string that contains a valid Kubernetes label key.  It stores
/// the original string and makes it accessible through standard traits.
// https://kubernetes.io/docs/concepts/overview/working-with-objects/labels/#syntax-and-character-set
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesLabelKey {
    inner: String,
}

lazy_static! {
    pub(crate) static ref KUBERNETES_LABEL_KEY: Regex = Regex::new(
        r"(?x)^
       (  # optional prefix
           [[:alnum:].-]{1,253}/  # DNS label characters followed by slash
       )?
       [[:alnum:]]  # at least one alphanumeric
       (
           ([[:alnum:]._-]{0,61})?  # more characters allowed in middle
           [[:alnum:]]  # have to end with alphanumeric
       )?
   $"
    )
    .unwrap();
}

impl TryFrom<&str> for KubernetesLabelKey {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesLabelKey")?;
        ensure!(
            KUBERNETES_LABEL_KEY.is_match(input),
            error::BigPatternSnafu {
                thing: "Kubernetes label key",
                input
            }
        );
        Ok(KubernetesLabelKey {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesLabelKey, "KubernetesLabelKey");

#[cfg(test)]
mod test_kubernetes_label_key {
    use super::KubernetesLabelKey;
    use std::convert::TryFrom;

    #[test]
    fn good_keys() {
        for ok in &[
            "no-prefix",
            "have.a/prefix",
            "more-chars_here.now",
            &"a".repeat(63),
            &format!("{}/{}", "a".repeat(253), "name"),
        ] {
            KubernetesLabelKey::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_keys() {
        for err in &[
            ".bad",
            "bad.",
            &"a".repeat(64),
            &format!("{}/{}", "a".repeat(254), "name"),
        ] {
            KubernetesLabelKey::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesLabelValue represents a string that contains a valid Kubernetes label value.  It
/// stores the original string and makes it accessible through standard traits.
// https://kubernetes.io/docs/concepts/overview/working-with-objects/labels/#syntax-and-character-set
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesLabelValue {
    inner: String,
}

lazy_static! {
    pub(crate) static ref KUBERNETES_LABEL_VALUE: Regex = Regex::new(
        r"(?x)
        ^$ |  # may be empty, or:
        ^
           [[:alnum:]]  # at least one alphanumeric
           (
               ([[:alnum:]._-]{0,61})?  # more characters allowed in middle
               [[:alnum:]]  # have to end with alphanumeric
           )?
        $
   "
    )
    .unwrap();
}

impl TryFrom<&str> for KubernetesLabelValue {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesLabelValue")?;
        ensure!(
            KUBERNETES_LABEL_VALUE.is_match(input),
            error::BigPatternSnafu {
                thing: "Kubernetes label value",
                input
            }
        );
        Ok(KubernetesLabelValue {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesLabelValue, "KubernetesLabelValue");

#[cfg(test)]
mod test_kubernetes_label_value {
    use super::KubernetesLabelValue;
    use std::convert::TryFrom;

    #[test]
    fn good_values() {
        for ok in &["", "more-chars_here.now", &"a".repeat(63)] {
            KubernetesLabelValue::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_values() {
        for err in &[".bad", "bad.", &"a".repeat(64)] {
            KubernetesLabelValue::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesTaintValue represents a string that contains a valid Kubernetes taint value, which is
/// like a label value, plus a colon, plus an "effect".  It stores the original string and makes it
/// accessible through standard traits.
///
/// Note: Kubelet won't launch if you specify an effect it doesn't know about, but we don't want to
/// gatekeep all possible values, so be careful.
// Note: couldn't find an exact spec for this.  Cobbling things together, and guessing a bit as to
// the syntax of the effect.
// https://kubernetes.io/docs/concepts/overview/working-with-objects/labels/#syntax-and-character-set
// https://kubernetes.io/docs/concepts/configuration/taint-and-toleration/
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesTaintValue {
    inner: String,
}

lazy_static! {
    pub(crate) static ref KUBERNETES_TAINT_VALUE: Regex = Regex::new(
        r"(?x)^
       (
          [[:alnum:]]  # values have to start with alphanumeric if they're specified
          (
             ([[:alnum:]._-]{0,61})?  # more characters allowed in middle
             [[:alnum:]]  # values have to end with alphanumeric
          )?  # only the first alphanumeric is required, further chars optional
       )? # the taint value is optional
       :  # separate the taint value from the effect
       [[:alnum:]]{1,253}  # effect
   $"
    )
    .unwrap();
}

impl TryFrom<&str> for KubernetesTaintValue {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesTaintValue")?;
        ensure!(
            KUBERNETES_TAINT_VALUE.is_match(input),
            error::BigPatternSnafu {
                thing: "Kubernetes taint value",
                input
            }
        );
        Ok(KubernetesTaintValue {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesTaintValue, "KubernetesTaintValue");

#[cfg(test)]
mod test_kubernetes_taint_value {
    use super::KubernetesTaintValue;
    use std::convert::TryFrom;

    #[test]
    fn good_values() {
        // All the examples from the docs linked above
        for ok in &[
            "value:NoSchedule",
            "value:PreferNoSchedule",
            "value:NoExecute",
            ":NoSchedule",
            "a:NoSchedule",
            "a-b:NoSchedule",
        ] {
            KubernetesTaintValue::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_values() {
        for err in &[
            ".bad",
            "bad.",
            &"a".repeat(254),
            "value:",
            ":",
            "-a:NoSchedule",
            "a-:NoSchedule",
        ] {
            KubernetesTaintValue::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesClusterName represents a string that contains a valid Kubernetes cluster name.  It
/// stores the original string and makes it accessible through standard traits.
// Note: this uses the EKS rules for cluster naming.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesClusterName {
    inner: String,
}

lazy_static! {
    pub(crate) static ref KUBERNETES_CLUSTER_NAME: Regex = Regex::new(
        // follow EKS cluster name requirements: https://docs.aws.amazon.com/eks/latest/APIReference/API_CreateCluster.html#API_CreateCluster_RequestSyntax
        r"^[0-9A-Za-z][A-Za-z0-9\-_]{0,99}$"
    )
    .unwrap();
}

impl TryFrom<&str> for KubernetesClusterName {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesClusterName")?;
        ensure!(
            !input.is_empty(),
            error::InvalidClusterNameSnafu {
                name: input,
                msg: "must not be empty"
            }
        );
        ensure!(
            KUBERNETES_CLUSTER_NAME.is_match(input),
            error::BigPatternSnafu {
                thing: "Kubernetes cluster name",
                input
            }
        );
        Ok(KubernetesClusterName {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesClusterName, "KubernetesClusterName");

#[cfg(test)]
mod test_kubernetes_cluster_name {
    use super::KubernetesClusterName;
    use std::convert::TryFrom;

    #[test]
    fn good_cluster_names() {
        for ok in &[
            "more-chars_here-123",
            "trailing-dash-",
            "under_score_",
            &"a".repeat(100),
        ] {
            KubernetesClusterName::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_values() {
        for err in &["", "bad.", "-bad", "_bad", "very bad", &"a".repeat(101)] {
            KubernetesClusterName::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesAuthenticationMode represents a string that is a valid authentication mode for the
/// kubelet.  It stores the original string and makes it accessible through standard traits.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesAuthenticationMode {
    inner: String,
}

impl TryFrom<&str> for KubernetesAuthenticationMode {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, error::Error> {
        crate::reject_control_chars(input, "KubernetesAuthenticationMode")?;
        ensure!(
            matches!(input, "aws" | "tls"),
            error::InvalidAuthenticationModeSnafu { input }
        );
        Ok(KubernetesAuthenticationMode {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesAuthenticationMode, "KubernetesAuthenticationMode");

#[cfg(test)]
mod test_kubernetes_authentication_mode {
    use super::KubernetesAuthenticationMode;
    use std::convert::TryFrom;

    #[test]
    fn good_modes() {
        for ok in &["aws", "tls"] {
            KubernetesAuthenticationMode::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_modes() {
        for err in &["", "anonymous"] {
            KubernetesAuthenticationMode::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesBootstrapToken represents a string that is a valid bootstrap token for Kubernetes.
/// It stores the original string and makes it accessible through standard traits.
// https://kubernetes.io/docs/reference/access-authn-authz/bootstrap-tokens/
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesBootstrapToken {
    inner: String,
}

lazy_static! {
    pub(crate) static ref KUBERNETES_BOOTSTRAP_TOKEN: Regex =
        Regex::new(r"^[a-z0-9]{6}\.[a-z0-9]{16}$").unwrap();
}

impl TryFrom<&str> for KubernetesBootstrapToken {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesBootstrapToken")?;
        ensure!(
            KUBERNETES_BOOTSTRAP_TOKEN.is_match(input),
            error::PatternSnafu {
                thing: "Kubernetes bootstrap token",
                pattern: KUBERNETES_BOOTSTRAP_TOKEN.clone(),
                input
            }
        );
        Ok(KubernetesBootstrapToken {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesBootstrapToken, "KubernetesBootstrapToken");

#[cfg(test)]
mod test_kubernetes_bootstrap_token {
    use super::KubernetesBootstrapToken;
    use std::convert::TryFrom;

    #[test]
    fn good_tokens() {
        for ok in &["abcdef.0123456789abcdef", "07401b.f395accd246ae52d"] {
            KubernetesBootstrapToken::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_names() {
        for err in &["", "ABCDEF.0123456789ABCDEF", "secret", &"a".repeat(23)] {
            KubernetesBootstrapToken::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesDefaultPodSysctlsKey represents a sysctl name used as a key in kubelet's
/// `defaultPodSysctls`.  Keys are quoted and separated by dots, e.g. "net.core.somaxconn".
///
/// Keys must match kubelet's sysctl name format with '.' as the only separator: one or more
/// segments of lowercase letters, digits, '-' and '_', each starting and ending with a letter or
/// digit.  kubelet also accepts '/', but Bottlerocket only allows '.' so each sysctl has a single
/// spelling.
///
/// Whether the sysctl is namespaced (and therefore usable as a pod default) is left to kubelet,
/// which owns that list; it can change between Kubernetes versions.  It stores the original
/// string and makes it accessible through standard traits.
// https://kubernetes.io/docs/tasks/administer-cluster/sysctl-cluster/#setting-sysctls-for-all-pods
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesDefaultPodSysctlsKey {
    inner: String,
}

lazy_static! {
    /// Pattern matching the name of a sysctl key in `defaultPodSysctls`: kubelet's
    /// `sysctlRegexp` (pkg/kubelet/apis/config/validation) restricted to the '.' separator.
    pub(crate) static ref KUBERNETES_DEFAULT_POD_SYSCTLS_KEY: Regex =
        Regex::new(r"^([a-z0-9]([-_a-z0-9]*[a-z0-9])?\.)*[a-z0-9]([-_a-z0-9]*[a-z0-9])?$")
            .unwrap();
}

/// Maximum length of a key in `defaultPodSysctls`.
const KUBERNETES_DEFAULT_POD_SYSCTLS_KEY_MAX_LEN: usize = 128;

impl TryFrom<&str> for KubernetesDefaultPodSysctlsKey {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesDefaultPodSysctlsKey")?;
        ensure!(
            !input.contains('/'),
            error::InvalidKubernetesDefaultPodSysctlsKeySnafu {
                input,
                msg: "must use '.' as the separator, not '/'".to_string(),
            }
        );
        ensure!(
            !input.contains(".."),
            error::InvalidKubernetesDefaultPodSysctlsKeySnafu {
                input,
                msg: "must not contain '..'".to_string(),
            }
        );
        ensure!(
            !input.starts_with('.'),
            error::InvalidKubernetesDefaultPodSysctlsKeySnafu {
                input,
                msg: "must not start with '.'".to_string(),
            }
        );
        ensure!(
            !input.ends_with('.'),
            error::InvalidKubernetesDefaultPodSysctlsKeySnafu {
                input,
                msg: "must not end with '.'".to_string(),
            }
        );
        ensure!(
            !input.chars().any(|c| c.is_ascii_uppercase()),
            error::InvalidKubernetesDefaultPodSysctlsKeySnafu {
                input,
                msg: "must be lowercase".to_string(),
            }
        );
        ensure!(
            input.len() <= KUBERNETES_DEFAULT_POD_SYSCTLS_KEY_MAX_LEN,
            error::InvalidKubernetesDefaultPodSysctlsKeySnafu {
                input,
                msg: format!(
                    "must be at most {} characters",
                    KUBERNETES_DEFAULT_POD_SYSCTLS_KEY_MAX_LEN
                ),
            }
        );
        ensure!(
            KUBERNETES_DEFAULT_POD_SYSCTLS_KEY.is_match(input),
            error::InvalidKubernetesDefaultPodSysctlsKeySnafu {
                input,
                msg: format!("must match pattern {}", *KUBERNETES_DEFAULT_POD_SYSCTLS_KEY),
            }
        );
        Ok(KubernetesDefaultPodSysctlsKey {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(
    KubernetesDefaultPodSysctlsKey,
    "KubernetesDefaultPodSysctlsKey"
);

#[cfg(test)]
mod test_kubernetes_default_pod_sysctls_key {
    use super::KubernetesDefaultPodSysctlsKey;
    use std::convert::TryFrom;

    #[test]
    fn good_keys() {
        for ok in &[
            "net.core.somaxconn",
            "net.ipv4.ip_local_port_range",
            "net.ipv4.conf.enp0s42f3.igmpv3_unsolicited_report_interval",
            "kernel.shm_rmid_forced",
            "kernel.sem",
            "fs.mqueue.msg_max",
            "kernel.domainname",
            "user.max_user_namespaces",
            // Format only: kubelet decides whether a key is namespaced
            "vm.swappiness",
            "net.ipv4.made_up",
            // Shortest allowed
            "a",
            // Longest allowed
            &"a".repeat(128),
            // Shortest multi-segment
            "a.b",
            // '-' and '_' inside a segment
            "net.ipv4.conf.eth-0_1.forwarding",
            // All allowed characters
            "a-0123456789_abcdefghijklmnopqrstuvwxyz.z",
        ] {
            KubernetesDefaultPodSysctlsKey::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_keys() {
        for err in &[
            // Too long
            &"a".repeat(129),
            // Too short
            "",
            // Slash separators are not supported
            "net/core/somaxconn",
            "net/ipv4.conf.enp0s42f3/igmpv3_unsolicited_report_interval",
            "/net.core.somaxconn",
            "net.ipv4.conf.eth0/100.rp_filter",
            // Empty segments, leading and trailing dot
            "net..core",
            "../net.core.somaxconn",
            ".net.core.somaxconn",
            "net.core.somaxconn.",
            ".",
            // Upper case
            "Net.core.somaxconn",
            "NET.CORE.SOMAXCONN",
            "net.ipv4.conf.ETH0.forwarding",
            // Segments must start and end with a letter or digit
            "-net.core",
            "net.core-",
            "net.-core.somaxconn",
            "net.core_.somaxconn",
            "_net.core",
            // Whitespace and control characters
            "net core somaxconn",
            "net.core.somaxconn ",
            " net.core.somaxconn",
            "net.core.somaxconn\n",
            "net.core\tsomaxconn",
            // Invalid characters
            "net.core.somaxconn!",
            "!",
            "@",
            "#",
            "$",
            "%",
            "^",
            "&",
            "*",
            "(",
            ")",
            "=",
            ":",
            "\"",
            "'",
            "\\",
            "|",
            "~",
            "`",
        ] {
            KubernetesDefaultPodSysctlsKey::try_from(*err).unwrap_err();
        }
    }

    #[test]
    fn slash_error_message() {
        let err = KubernetesDefaultPodSysctlsKey::try_from("net/core/somaxconn")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "Invalid Kubernetes default pod sysctls key 'net/core/somaxconn': \
             must use '.' as the separator, not '/'"
        );
    }

    #[test]
    fn trailing_dot_error_message() {
        let err = KubernetesDefaultPodSysctlsKey::try_from("net.core.somaxconn.")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "Invalid Kubernetes default pod sysctls key 'net.core.somaxconn.': \
             must not end with '.'"
        );
    }

    #[test]
    fn uppercase_error_message() {
        let err = KubernetesDefaultPodSysctlsKey::try_from("Net.core.somaxconn")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "Invalid Kubernetes default pod sysctls key 'Net.core.somaxconn': \
             must be lowercase"
        );
    }

    #[test]
    fn serde_round_trip() {
        let key: KubernetesDefaultPodSysctlsKey =
            serde_json::from_str(r#""net.core.somaxconn""#).unwrap();
        assert_eq!(key.as_ref(), "net.core.somaxconn");
        assert_eq!(
            serde_json::to_string(&key).unwrap(),
            r#""net.core.somaxconn""#
        );
        assert!(
            serde_json::from_str::<KubernetesDefaultPodSysctlsKey>(r#""net/core/somaxconn""#)
                .is_err()
        );
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesEvictionKey represents a string that contains a valid Kubernetes eviction key.
/// https://kubernetes.io/docs/tasks/administer-cluster/out-of-resource/

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, Scalar)]
#[serde(rename_all = "lowercase")]
pub enum KubernetesEvictionKey {
    #[serde(rename = "memory.available")]
    MemoryAvailable,
    #[serde(rename = "nodefs.available")]
    NodefsAvailable,
    #[serde(rename = "nodefs.inodesFree")]
    NodefsInodesFree,
    #[serde(rename = "imagefs.available")]
    ImagefsAvailable,
    #[serde(rename = "imagefs.inodesFree")]
    ImagefsInodesFree,
    #[serde(rename = "pid.available")]
    PidAvailable,
}

#[cfg(test)]
mod test_kubernetes_eviction_key {
    use super::KubernetesEvictionKey;
    use std::convert::TryFrom;

    #[test]
    fn good_eviction_key() {
        for ok in &[
            "memory.available",
            "nodefs.available",
            "nodefs.inodesFree",
            "imagefs.available",
            "imagefs.inodesFree",
            "pid.available",
        ] {
            KubernetesEvictionKey::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_eviction_key() {
        for err in &["", "storage.available", ".bad", "bad.", &"a".repeat(64)] {
            KubernetesEvictionKey::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesThresholdValue represents a string that contains a valid kubernetes threshold value.

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesThresholdValue {
    inner: String,
}

// Regular expression of Kubernetes quantity. i.e. 128974848, 129e6, 129M, 123Mi
lazy_static! {
    pub(crate) static ref KUBERNETES_QUANTITY: Regex = Regex::new(
        r"(?x)
        # format1 for scientific notations (e.g. 123e4) or:
        ^([+-]?[0-9.]+)((e)?[0-9]*)$ |
        # format2 for values with unit suffixes [EPTGMK] and [EiPiTiGiMiKi] (e.g. 100K or 100Ki),
        # or no units (e.g. 100) or:
        ^([+-]?[0-9.]+)((E|P|T|G|M|K)i?)?$ |
        # format3 for values with unit suffixes [numk] (e.g. 100n 1000k)
        ^([+-]?[0-9.]+)(n|u|m|k)?$
   "
    )
    .unwrap();
}

impl TryFrom<&str> for KubernetesThresholdValue {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesThresholdValue")?;
        if let Some(stripped) = input.strip_suffix('%') {
            let input_f32 = stripped
                .parse::<f32>()
                .context(error::InvalidPercentageSnafu { input })?;
            ensure!(
                (0.0..100.0).contains(&input_f32),
                error::InvalidThresholdPercentageSnafu { input }
            );
        } else {
            ensure!(
                KUBERNETES_QUANTITY.is_match(input),
                error::PatternSnafu {
                    thing: "Kubernetes quantity",
                    pattern: KUBERNETES_QUANTITY.clone(),
                    input
                }
            );
        }
        Ok(KubernetesThresholdValue {
            inner: input.to_string(),
        })
    }
}
string_impls_for!(KubernetesThresholdValue, "KubernetesThresholdValue");

#[cfg(test)]
mod test_kubernetes_threshold_value {
    use super::KubernetesThresholdValue;
    use std::convert::TryFrom;

    #[test]
    fn good_kubernetes_threshold_value() {
        for ok in &[
            "10%", "129e6", "10Mi", "1024M", "1Gi", "120Ki", "1Ti", "1000n", "100m",
        ] {
            KubernetesThresholdValue::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_kubernetes_threshold_value() {
        for err in &[
            "",
            "anything%",
            "12ki",
            "100e23m",
            "1100KTi",
            "100Kiii",
            "1000i",
            &"a".repeat(64),
        ] {
            KubernetesThresholdValue::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesReservedResourceKey represents a string that contains a valid Kubernetes kubeReserved
/// and systemReserved resources i.e. cpu, memory.
/// https://kubernetes.io/docs/tasks/administer-cluster/reserve-compute-resources/

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesReservedResourceKey {
    inner: String,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ReservedResources {
    Cpu,
    Memory,
    #[serde(rename = "ephemeral-storage")]
    EphemeralStorage,
    Pid,
}

impl TryFrom<&str> for KubernetesReservedResourceKey {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesReservedResourceKey")?;
        serde_plain::from_str::<ReservedResources>(input).context(
            error::InvalidPlainValueSnafu {
                field: "Reserved sources key",
            },
        )?;
        Ok(KubernetesReservedResourceKey {
            inner: input.to_string(),
        })
    }
}
string_impls_for!(
    KubernetesReservedResourceKey,
    "KubernetesReservedResourceKey"
);

#[cfg(test)]
mod test_reserved_resources_key {
    use super::KubernetesReservedResourceKey;
    use std::convert::TryFrom;

    #[test]
    fn good_reserved_resources_key() {
        for ok in &["cpu", "memory", "ephemeral-storage", "pid"] {
            KubernetesReservedResourceKey::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_reserved_resources_key() {
        for err in &["", "cpa", ".bad", "bad.", &"a".repeat(64)] {
            KubernetesReservedResourceKey::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesQuantityValue represents a string that contains a valid kubernetes quantity value.
/// https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesQuantityValue {
    inner: String,
}

impl TryFrom<&str> for KubernetesQuantityValue {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesQuantityValue")?;
        ensure!(
            KUBERNETES_QUANTITY.is_match(input),
            error::PatternSnafu {
                thing: "Kubernetes quantity",
                pattern: KUBERNETES_QUANTITY.clone(),
                input
            }
        );

        Ok(KubernetesQuantityValue {
            inner: input.to_string(),
        })
    }
}
string_impls_for!(KubernetesQuantityValue, "KubernetesQuantityValue");

#[cfg(test)]
mod test_kubernetes_quantity_value {
    use super::KubernetesQuantityValue;
    use std::convert::TryFrom;

    #[test]
    fn good_kubernetes_quantity_value() {
        for ok in &[
            "129e6", "10Mi", "1024M", "1Gi", "120Ki", "1Ti", "1000n", "100m",
        ] {
            KubernetesQuantityValue::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_kubernetes_quantity_value() {
        for err in &[
            "",
            "12%",
            "anything%",
            "12ki",
            "100e23m",
            "1100KTi",
            "100Kiii",
            "1000i",
            &"a".repeat(64),
        ] {
            KubernetesQuantityValue::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesCloudProvider represents a string that is a valid cloud provider for the
/// kubelet.  It stores the original string and makes it accessible through standard traits.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesCloudProvider {
    inner: String,
}

impl TryFrom<&str> for KubernetesCloudProvider {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, error::Error> {
        crate::reject_control_chars(input, "KubernetesCloudProvider")?;
        // Kubelet expects the empty string to be double-quoted when be passed to `--cloud-provider`
        let cloud_provider = if input.is_empty() { "\"\"" } else { input };
        ensure!(
            matches!(cloud_provider, "aws" | "external" | "\"\""),
            error::InvalidCloudProviderSnafu {
                input: cloud_provider
            }
        );
        Ok(KubernetesCloudProvider {
            inner: cloud_provider.to_string(),
        })
    }
}

string_impls_for!(KubernetesCloudProvider, "KubernetesCloudProvider");

#[cfg(test)]
mod test_kubernetes_cloud_provider {
    use super::KubernetesCloudProvider;
    use std::convert::TryFrom;

    #[test]
    fn allowed_providers() {
        for ok in &["aws", "external", "\"\"", ""] {
            KubernetesCloudProvider::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn disallowed_providers() {
        {
            let err = &"internal";
            KubernetesCloudProvider::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// CpuManagerPolicy represents a string that contains a valid cpu management policy. Default: none
/// https://kubernetes.io/docs/tasks/administer-cluster/cpu-management-policies/

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct CpuManagerPolicy {
    inner: String,
}
#[derive(Debug, Clone, Eq, PartialEq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ValidCpuManagerPolicy {
    #[serde(alias = "Static")]
    Static,
    #[serde(alias = "None")]
    None,
}

impl TryFrom<&str> for CpuManagerPolicy {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "CpuManagerPolicy")?;
        serde_plain::from_str::<ValidCpuManagerPolicy>(input)
            .context(error::InvalidCpuManagerPolicySnafu { input })?;
        Ok(CpuManagerPolicy {
            inner: input.to_string(),
        })
    }
}
string_impls_for!(CpuManagerPolicy, "CpuManagerPolicy");

#[cfg(test)]
mod test_cpu_manager_policy {
    use super::CpuManagerPolicy;
    use std::convert::TryFrom;

    #[test]
    fn good_cpu_manager_policy() {
        for ok in &["Static", "static", "None", "none"] {
            CpuManagerPolicy::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_cpu_manager_policy() {
        for err in &["", "bad", "100", &"a".repeat(64)] {
            CpuManagerPolicy::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesDurationValue represents a string that contains a valid Kubernetes duration value.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct KubernetesDurationValue {
    inner: String,
}

lazy_static! {
    pub(crate) static ref KUBERNETES_DURATION_VALUE: Regex = Regex::new(
        r"^(([0-9]+\.)?[0-9]+h)?(([0-9]+\.)?[0-9]+m)?(([0-9]+\.)?[0-9]+s)?(([0-9]+\.)?[0-9]+ms)?$"
    )
    .unwrap();
}

impl TryFrom<&str> for KubernetesDurationValue {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "KubernetesDurationValue")?;
        ensure!(
            !input.is_empty(),
            error::InvalidKubernetesDurationValueSnafu { input }
        );
        ensure!(
            KUBERNETES_DURATION_VALUE.is_match(input),
            error::InvalidKubernetesDurationValueSnafu { input }
        );
        Ok(KubernetesDurationValue {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(KubernetesDurationValue, "KubernetesDurationValue");

#[cfg(test)]
mod test_kubernetes_duration_value {
    use super::KubernetesDurationValue;
    use std::convert::TryFrom;

    #[test]
    fn good_tokens() {
        for ok in &[
            "9ms",
            "99s",
            "20m",
            "1h",
            "1h2m3s10ms",
            "4m5s10ms",
            "2h3s10ms",
            "1.5h3.5m",
        ] {
            KubernetesDurationValue::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_names() {
        for err in &[
            "",
            "100",
            "...3ms",
            "1..5s",
            "ten second",
            "1m2h",
            "9ns",
            &"a".repeat(23),
        ] {
            KubernetesDurationValue::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// TopologyManagerScope represents a string that contains a valid topology management scope. Default: container
/// https://kubernetes.io/docs/tasks/administer-cluster/topology-manager/

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct TopologyManagerScope {
    inner: String,
}
#[derive(Debug, Clone, Eq, PartialEq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ValidTopologyManagerScope {
    Container,
    Pod,
}

impl TryFrom<&str> for TopologyManagerScope {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "TopologyManagerScope")?;
        serde_plain::from_str::<ValidTopologyManagerScope>(input)
            .context(error::InvalidTopologyManagerScopeSnafu { input })?;
        Ok(TopologyManagerScope {
            inner: input.to_string(),
        })
    }
}
string_impls_for!(TopologyManagerScope, "TopologyManagerScope");

#[cfg(test)]
mod test_topology_manager_scope {
    use super::TopologyManagerScope;
    use std::convert::TryFrom;

    #[test]
    fn good_topology_manager_scope() {
        for ok in &["container", "pod"] {
            TopologyManagerScope::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_topology_manager_scope() {
        for err in &["", "bad", "100", &"a".repeat(64)] {
            TopologyManagerScope::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// TopologyManagerPolicy represents a string that contains a valid topology management policy. Default: none
/// https://kubernetes.io/docs/tasks/administer-cluster/topology-manager/

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct TopologyManagerPolicy {
    inner: String,
}
#[derive(Debug, Clone, Eq, PartialEq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ValidTopologyManagerPolicy {
    None,
    Restricted,
    #[serde(rename = "best-effort")]
    BestEffort,
    #[serde(rename = "single-numa-node")]
    SingleNumaNode,
}

impl TryFrom<&str> for TopologyManagerPolicy {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "TopologyManagerPolicy")?;
        serde_plain::from_str::<ValidTopologyManagerPolicy>(input)
            .context(error::InvalidTopologyManagerPolicySnafu { input })?;
        Ok(TopologyManagerPolicy {
            inner: input.to_string(),
        })
    }
}
string_impls_for!(TopologyManagerPolicy, "TopologyManagerPolicy");

#[cfg(test)]
mod test_topology_manager_policy {
    use super::TopologyManagerPolicy;
    use std::convert::TryFrom;

    #[test]
    fn good_topology_manager_policy() {
        for ok in &["none", "restricted", "best-effort", "single-numa-node"] {
            TopologyManagerPolicy::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_topology_manager_policy() {
        for err in &["", "bad", "100", &"a".repeat(64)] {
            TopologyManagerPolicy::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// This enum is used by `IntegerPercent` to "remember" how the number was deserialized.
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum IntegerPercentMode {
    Number,
    String,
}

/// This type allows for the representation of `imageGCHighThresholdPercent` and
/// `imageGCHighThresholdPercent` as numbers in Bottlerocket userdata and API interactions.
/// See https://github.com/bottlerocket-os/bottlerocket/issues/2883
///
/// The type "remembers" whether it was deserialized from a string or a number and reserializes the
/// same way. This allows for backward compatibility where users may expect these to be strings, but
/// allows for new userdata/API-interactions to represent these as numbers.
///
/// ## About Kubernetes GC Threshold Percent
///
/// `imageGCHighThresholdPercent` and `imageGCHighThresholdPercent` are percentages of disk usage
/// after which image garbage collection is always run. The percent is calculated by dividing by
/// 100, so this field must be between 0 and 100, inclusive. When specified, the value of
/// `imageGCHighThresholdPercent` must be greater than `imageGCHighThresholdPercent`, however this
/// is not enforced by the Bottlerocket API.
/// Default: 85
/// https://kubernetes.io/docs/reference/config-api/kubelet-config.v1beta1/
///
#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct IntegerPercent {
    value: i32,
    mode: IntegerPercentMode,
}

impl IntegerPercent {
    fn new(value: i32, mode: IntegerPercentMode) -> Result<Self, error::Error> {
        ensure!(
            (IMAGE_GC_THRESHOLD_MIN..=IMAGE_GC_THRESHOLD_MAX).contains(&value),
            error::InvalidImageGCLowThresholdPercentSnafu {
                input: value.to_string(),
                msg: "must be between 0 and 100 (inclusive)"
            }
        );
        Ok(Self { value, mode })
    }
}

impl Display for IntegerPercent {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.value, f)
    }
}

impl Serialize for IntegerPercent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self.mode {
            IntegerPercentMode::Number => self.value.serialize(serializer),
            IntegerPercentMode::String => {
                let s = self.value.to_string();
                s.serialize(serializer)
            }
        }
    }
}

impl<'de> Deserialize<'de> for IntegerPercent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // We need to deserialize it first into a type that can handle both numbers and strings.
        let json_value = Value::deserialize(deserializer)?;

        // We expect the json_value to be either a string or a number, but either way we need to
        // convert it to a string and parse it because we cannot cast a json number to i32.
        let (s, mode) = match &json_value {
            Value::Number(n) => (n.to_string(), IntegerPercentMode::Number),
            Value::String(s) => (s.clone(), IntegerPercentMode::String),
            _ => {
                return Err(D::Error::custom(format!(
                    "Unable to deserialize value, it is not a number or a string: {json_value:?}",
                )))
            }
        };

        let value = s
            .parse::<i32>()
            .map_err(|e| D::Error::custom(format!("Unable to parse {s} as an integer: {e}")))?;

        // This new function will clamp the range to 0..100 with a nice error message.
        Self::new(value, mode).map_err(|e| D::Error::custom(e.to_string()))
    }
}

#[cfg(test)]
mod test_integer_percent {
    use super::{IntegerPercent, IntegerPercentMode};
    use serde::{Deserialize, Serialize};
    use serde_json::json;
    use serde_plain::derive_fromstr_from_deserialize;
    use std::fmt::Debug;
    use std::str::FromStr;

    #[derive(Debug, Serialize, Deserialize)]
    struct Object {
        number: IntegerPercent,
    }

    #[test]
    fn valid_string_42() {
        let json_value = json!({"number":"42"});
        let json = serde_json::to_string_pretty(&json_value).unwrap();
        let object: Object = serde_json::from_value(json_value).unwrap();
        assert_eq!(object.number.value, 42);
        assert!(matches!(object.number.mode, IntegerPercentMode::String));
        let serialized = serde_json::to_string_pretty(&object).unwrap();
        assert_eq!(json, serialized);
    }

    #[test]
    fn valid_number_42() {
        let json_value = json!({"number":42});
        let json = serde_json::to_string_pretty(&json_value).unwrap();
        let object: Object = serde_json::from_value(json_value).unwrap();
        assert_eq!(object.number.value, 42);
        assert!(matches!(object.number.mode, IntegerPercentMode::Number));
        let serialized = serde_json::to_string_pretty(&object).unwrap();
        assert_eq!(json, serialized);
    }

    #[test]
    fn invalid_string_not_a_number() {
        let json_value = json!({"number":"foo"});
        assert!(serde_json::from_value::<Object>(json_value).is_err());
    }

    #[test]
    fn invalid_string_out_of_range() {
        let json_value = json!({"number":"99999999"});
        assert!(serde_json::from_value::<Object>(json_value).is_err());
    }

    #[test]
    fn invalid_number_out_of_range() {
        let json_value = json!({"number":99999999});
        assert!(serde_json::from_value::<Object>(json_value).is_err());
    }

    // Adding these impls to preserve legacy tests as they were written.
    derive_fromstr_from_deserialize!(IntegerPercent);
    impl TryFrom<&str> for IntegerPercent {
        type Error = serde_plain::Error;
        fn try_from(value: &str) -> Result<Self, Self::Error> {
            Self::from_str(value)
        }
    }

    // legacy test 1: good values should succeed
    #[test]
    fn image_gc_threshold_percent_between_0_and_100_inclusive() {
        for ok in &["0", "1", "99", "100"] {
            IntegerPercent::try_from(*ok).unwrap();
        }
    }

    // legacy test 2: values too low should return Errors
    #[test]
    fn image_gc_threshold_percent_less_than_0_fails() {
        IntegerPercent::try_from("-1").unwrap_err();
    }

    // legacy test 3: values too high should return Errors
    #[test]
    fn image_gc_threshold_percent_greater_than_100_fails() {
        IntegerPercent::try_from("101").unwrap_err();
    }

    // pseudo-legacy test 4: empty values should return Errors
    #[test]
    fn image_gc_threshold_percent_empty() {
        IntegerPercent::try_from("").unwrap_err();
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesClusterDnsIp represents the --cluster-dns settings for kubelet.
///
/// This model allows the value to be either a list of IPs, or a single IP string
/// for backwards compatibility.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum KubernetesClusterDnsIp {
    Scalar(IpAddr),
    Vector(Vec<IpAddr>),
}

impl KubernetesClusterDnsIp {
    pub fn iter<'a>(&'a self) -> Box<dyn Iterator<Item = &'a IpAddr> + 'a> {
        match self {
            Self::Scalar(inner) => Box::new(std::iter::once(inner)),
            Self::Vector(inner) => Box::new(inner.iter()),
        }
    }
}

impl IntoIterator for KubernetesClusterDnsIp {
    type Item = IpAddr;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Scalar(inner) => vec![inner],
            Self::Vector(inner) => inner,
        }
        .into_iter()
    }
}

#[cfg(test)]
mod test_cluster_dns_ip {
    use super::KubernetesClusterDnsIp;
    use std::net::IpAddr;
    use std::str::FromStr;

    #[test]
    fn test_parse_cluster_dns_ip_from_str() {
        assert_eq!(
            serde_json::from_str::<KubernetesClusterDnsIp>(r#""127.0.0.1""#).unwrap(),
            KubernetesClusterDnsIp::Scalar(IpAddr::from_str("127.0.0.1").unwrap())
        );
        assert_eq!(
            serde_json::from_str::<KubernetesClusterDnsIp>(r#""::1""#).unwrap(),
            KubernetesClusterDnsIp::Scalar(IpAddr::from_str("::1").unwrap())
        );
    }

    #[test]
    fn test_parse_cluster_dns_ip_from_list() {
        assert_eq!(
            serde_json::from_str::<KubernetesClusterDnsIp>(r#"[]"#).unwrap(),
            KubernetesClusterDnsIp::Vector(vec![])
        );
        assert_eq!(
            serde_json::from_str::<KubernetesClusterDnsIp>(r#"["127.0.0.1", "::1"]"#).unwrap(),
            KubernetesClusterDnsIp::Vector(vec![
                IpAddr::from_str("127.0.0.1").unwrap(),
                IpAddr::from_str("::1").unwrap()
            ])
        );
    }

    #[test]
    fn test_iter_cluster_dns_ips() {
        assert_eq!(
            KubernetesClusterDnsIp::Vector(vec![])
                .iter()
                .collect::<Vec<&IpAddr>>(),
            Vec::<&IpAddr>::new(),
        );

        assert_eq!(
            KubernetesClusterDnsIp::Vector(vec![
                IpAddr::from_str("127.0.0.1").unwrap(),
                IpAddr::from_str("::1").unwrap()
            ])
            .iter()
            .collect::<Vec<&IpAddr>>(),
            vec![
                &IpAddr::from_str("127.0.0.1").unwrap(),
                &IpAddr::from_str("::1").unwrap()
            ]
        );

        assert_eq!(
            KubernetesClusterDnsIp::Scalar(IpAddr::from_str("127.0.0.1").unwrap())
                .iter()
                .collect::<Vec<&IpAddr>>(),
            vec![&IpAddr::from_str("127.0.0.1").unwrap()],
        );
    }

    #[test]
    fn test_first_cluster_dns_ips() {
        assert_eq!(KubernetesClusterDnsIp::Vector(vec![]).iter().next(), None);

        assert_eq!(
            KubernetesClusterDnsIp::Vector(vec![
                IpAddr::from_str("127.0.0.1").unwrap(),
                IpAddr::from_str("::1").unwrap()
            ])
            .iter()
            .next(),
            Some(&IpAddr::from_str("127.0.0.1").unwrap())
        );

        assert_eq!(
            KubernetesClusterDnsIp::Scalar(IpAddr::from_str("127.0.0.1").unwrap())
                .iter()
                .next(),
            Some(&IpAddr::from_str("127.0.0.1").unwrap())
        );
    }
}

type EnvVarMap = HashMap<SingleLineString, SingleLineString>;

/// CredentialProvider contains the settings for a credential provider for use
/// in CredentialProviderConfig.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct CredentialProvider {
    enabled: bool,
    image_patterns: Vec<SingleLineString>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_duration: Option<KubernetesDurationValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    environment: Option<EnvVarMap>,
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesCPUManagerPolicyOption values are the possible option names for the cpuManagerPolicyOptions.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, Scalar)]
pub enum KubernetesCPUManagerPolicyOption {
    #[serde(rename = "full-pcpus-only")]
    FullPCPUsOnly,
    #[serde(rename = "distribute-cpus-across-numa")]
    DistributeCPUsAcrossNUMA,
    #[serde(rename = "prefer-align-cpus-by-uncorecache")]
    PreferAlignCPUsByUncorecache,
    #[serde(rename = "strict-cpu-reservation")]
    StrictCPUReservation,
}

#[cfg(test)]
mod test_kubernetes_cpu_manager_policy_option {
    use super::KubernetesCPUManagerPolicyOption;
    use std::convert::TryFrom;

    #[test]
    fn good_cpu_manager_policy_option() {
        for ok in &[
            "full-pcpus-only",
            "distribute-cpus-across-numa",
            "prefer-align-cpus-by-uncorecache",
            "strict-cpu-reservation",
        ] {
            KubernetesCPUManagerPolicyOption::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_cpu_manager_policy_option() {
        for err in &["fullPCPUSOnly", "", "align-by-socket"] {
            KubernetesCPUManagerPolicyOption::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesMemoryReservationKey represents a string that contains a valid Kubernetes memory
/// resource reservation key.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, Scalar)]
pub enum KubernetesMemoryReservationKey {
    #[serde(rename = "memory")]
    Memory,
    #[serde(rename = "hugepages-2Mi")]
    HugePages2Mi,
    #[serde(rename = "hugepages-1Gi")]
    HugePages1Gi,
}

#[cfg(test)]
mod test_memory_reservation_key {
    use super::KubernetesMemoryReservationKey;
    use std::convert::TryFrom;

    #[test]
    fn good_memory_reservation_key() {
        for ok in &["memory", "hugepages-2Mi", "hugepages-1Gi"] {
            KubernetesMemoryReservationKey::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_memory_reservation_key() {
        for err in &["", "cpu", "hugepages-1Mi", "HugePages_1Gi", &"a".repeat(64)] {
            KubernetesMemoryReservationKey::try_from(*err).unwrap_err();
        }
    }
}

/// KubernetesMemoryReservation enables setting kubelet reserved memory values.
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct KubernetesMemoryReservation {
    enabled: bool,
    #[serde(flatten)]
    limits: HashMap<KubernetesMemoryReservationKey, KubernetesQuantityValue>,
}

/// KubernetesMemoryManagerPolicy represents the valid options for the memory manager policy.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, Scalar)]
pub enum KubernetesMemoryManagerPolicy {
    #[serde(alias = "static")]
    Static,
    #[serde(alias = "none")]
    None,
}

#[cfg(test)]
mod test_kubernetes_memory_manager_policy {
    use super::KubernetesMemoryManagerPolicy;
    use std::convert::TryFrom;

    #[test]
    fn good_policy_key() {
        for ok in &["Static", "static", "None", "none"] {
            KubernetesMemoryManagerPolicy::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_policy_key() {
        for err in &["", "dynamic", &"a".repeat(64)] {
            KubernetesMemoryManagerPolicy::try_from(*err).unwrap_err();
        }
    }
}

/// KubernetesMemoryReservationPolicy represents how kubelet applies cgroup v2 memory protection.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, Scalar)]
pub enum KubernetesMemoryReservationPolicy {
    #[serde(alias = "none")]
    None,
    #[serde(alias = "tiered-reservation")]
    TieredReservation,
}

#[cfg(test)]
mod test_kubernetes_memory_reservation_policy {
    use super::KubernetesMemoryReservationPolicy;
    use std::convert::TryFrom;

    #[test]
    fn good_policy() {
        for ok in &["None", "none", "TieredReservation", "tiered-reservation"] {
            KubernetesMemoryReservationPolicy::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_policy() {
        for err in &["", "static", "tiered", &"a".repeat(64)] {
            KubernetesMemoryReservationPolicy::try_from(*err).unwrap_err();
        }
    }
}

/// KubernetesMemoryThrottlingFactor controls where kubelet places memory.high relative to a
/// container's memory limit or node allocatable memory.
#[derive(Debug, Copy, Clone, PartialEq, Scalar)]
pub struct KubernetesMemoryThrottlingFactor {
    inner: f64,
}

impl Validate for KubernetesMemoryThrottlingFactor {
    fn validate<T>(input: T) -> Result<Self, ValidationError>
    where
        T: Into<<Self as bottlerocket_scalar::traits::Scalar>::Inner>,
    {
        let input = input.into();
        if input.is_finite() && input > 0.0 && input <= 1.0 {
            Ok(Self { inner: input })
        } else {
            Err(ValidationError::new(
                "memory throttling factor must be greater than 0 and less than or equal to 1",
            ))
        }
    }
}

#[cfg(test)]
mod test_kubernetes_memory_throttling_factor {
    use super::KubernetesMemoryThrottlingFactor;
    use std::convert::TryFrom;

    #[test]
    fn good_factor() {
        for ok in [0.0001, 0.8, 1.0] {
            assert_eq!(KubernetesMemoryThrottlingFactor::try_from(ok).unwrap(), ok);
        }
    }

    #[test]
    fn bad_factor() {
        for err in [f64::NEG_INFINITY, -0.1, 0.0, 1.1, f64::INFINITY, f64::NAN] {
            KubernetesMemoryThrottlingFactor::try_from(err).unwrap_err();
        }
    }
}

/// KubernetesHostnameOverrideSource represents a string that is a valid hostname override source.
/// This is used to configure different node name modes for Kubernetes nodes.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, Scalar)]
pub enum KubernetesHostnameOverrideSource {
    #[serde(rename = "private-dns-name")]
    PrivateDNSName,
    #[serde(rename = "instance-id")]
    InstanceID,
}

#[cfg(test)]
mod test_hostname_override_source {
    use crate::KubernetesHostnameOverrideSource;

    #[test]
    fn good_override() {
        for ok in &["private-dns-name", "instance-id"] {
            KubernetesHostnameOverrideSource::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_override() {
        for err in &["", "invalid", &"a".repeat(64)] {
            KubernetesHostnameOverrideSource::try_from(*err).unwrap_err();
        }
    }
}

/// KubernetesMemorySwapBehavior represents the valid options for the memory swap behavior.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize, Scalar)]
pub enum KubernetesMemorySwapBehavior {
    #[serde(alias = "no-swap")]
    NoSwap,
    #[serde(alias = "limited-swap")]
    LimitedSwap,
}

#[cfg(test)]
mod test_kubernetes_memory_swap_behavior {
    use super::KubernetesMemorySwapBehavior;
    use std::convert::TryFrom;

    #[test]
    fn good_swap_behavior() {
        for ok in &["NoSwap", "no-swap", "LimitedSwap", "limited-swap"] {
            KubernetesMemorySwapBehavior::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_swap_behavior() {
        for err in &["", "bad", "100", &"a".repeat(64)] {
            KubernetesMemorySwapBehavior::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesIdsPerPodValue represents an integer that contains a valid Kubernetes idsPerPod value.
/// Must be a multiple of 65536 and less than 1<<32. Upstream validation:
/// https://github.com/kubernetes/kubernetes/blob/master/pkg/kubelet/apis/config/validation/validation_linux.go
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(try_from = "i64", into = "i64")]
pub struct KubernetesIdsPerPodValue {
    inner: i64,
}

impl TryFrom<i64> for KubernetesIdsPerPodValue {
    type Error = error::Error;

    fn try_from(input: i64) -> Result<Self, Self::Error> {
        ensure!(
            input % 65536 == 0 && input < (1i64 << 32),
            error::InvalidKubernetesIdsPerPodValueSnafu { input }
        );
        Ok(KubernetesIdsPerPodValue { inner: input })
    }
}

impl From<KubernetesIdsPerPodValue> for i64 {
    fn from(val: KubernetesIdsPerPodValue) -> Self {
        val.inner
    }
}

#[cfg(test)]
mod test_kubernetes_ids_per_pod_value {
    use super::KubernetesIdsPerPodValue;
    use std::convert::TryFrom;

    #[test]
    fn good_values() {
        for ok in &[0, 65536, 131072, 196608, 4294901760] {
            KubernetesIdsPerPodValue::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_values() {
        for err in &[1, 65535, 65537, 4294967296] {
            KubernetesIdsPerPodValue::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// MaxAllowableNumaNodesValue represents a valid value for the topology manager
/// `max-allowable-numa-nodes` policy option. Must be >= 8 (the default). Upstream validation:
/// https://github.com/kubernetes/kubernetes/blob/473b7635de1d1af0fe2663922e1ca042c99cd1fa/pkg/kubelet/cm/topologymanager/policy_options.go#L89
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct MaxAllowableNumaNodesValue {
    inner: u32,
}

impl TryFrom<u32> for MaxAllowableNumaNodesValue {
    type Error = error::Error;

    fn try_from(input: u32) -> Result<Self, Self::Error> {
        ensure!(
            input >= 8,
            error::InvalidMaxAllowableNumaNodesValueSnafu { input }
        );
        Ok(MaxAllowableNumaNodesValue { inner: input })
    }
}

impl From<MaxAllowableNumaNodesValue> for u32 {
    fn from(val: MaxAllowableNumaNodesValue) -> Self {
        val.inner
    }
}

#[cfg(test)]
mod test_kubernetes_max_allowable_numa_nodes_value {
    use super::MaxAllowableNumaNodesValue;
    use std::convert::TryFrom;

    #[test]
    fn good_values() {
        for ok in &[8, 9, 16, 64] {
            MaxAllowableNumaNodesValue::try_from(*ok).unwrap();
        }
    }

    #[test]
    fn bad_values() {
        for err in &[0, 1, 7, 3] {
            MaxAllowableNumaNodesValue::try_from(*err).unwrap_err();
        }
    }
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// KubernetesTopologyManagerPolicyOptions contains the settings to control Topology Management Policies on a node.
#[model(impl_default = true)]
pub struct KubernetesTopologyManagerPolicyOptions {
    prefer_closest_numa_nodes: bool,
    max_allowable_numa_nodes: MaxAllowableNumaNodesValue,
}

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// NvidiaDevicePluginSettings contains the device sharing and partitioning related settings for Nvidia gpu.
#[model(impl_default = true)]
pub struct NvidiaDevicePluginSettings {
    enabled: bool,
    pass_device_specs: bool,
    device_id_strategy: NvidiaDeviceIdStrategy,
    device_list_strategy: NvidiaDeviceListStrategy,
    device_sharing_strategy: NvidiaDeviceSharingStrategy,
    time_slicing: NvidiaTimeSlicingSettings,
    mps: NvidiaMpsSettings,
    device_partitioning_strategy: NvidiaDevicePartitioningStrategy,
    mig: NvidiaMigSettings,
    disable_health_checks: NvidiaDisableHealthChecks,
}

/// NvidiaDisableHealthChecks sets the device plugin's `DP_DISABLE_HEALTHCHECKS` environment
/// variable, which stops the listed Xid events from marking GPUs unhealthy.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", try_from = "NvidiaDisableHealthChecksInput")]
pub enum NvidiaDisableHealthChecks {
    All,
    #[serde(untagged)]
    Xids(BTreeSet<NonZeroU64>),
}

impl NvidiaDisableHealthChecks {
    pub const ALL: &'static str = "all";
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NvidiaDisableHealthChecksInput {
    Keyword(String),
    Xids(Vec<Value>),
    Other(Value),
}

impl TryFrom<NvidiaDisableHealthChecksInput> for NvidiaDisableHealthChecks {
    type Error = error::Error;

    fn try_from(input: NvidiaDisableHealthChecksInput) -> Result<Self, Self::Error> {
        match input {
            NvidiaDisableHealthChecksInput::Keyword(keyword) => {
                let normalized = keyword.trim().to_lowercase();
                match normalized.as_str() {
                    Self::ALL => Ok(Self::All),
                    "" => Ok(Self::Xids(BTreeSet::new())),
                    _ => error::InvalidNvidiaDisableHealthChecksKeywordSnafu { input: keyword }
                        .fail(),
                }
            }
            NvidiaDisableHealthChecksInput::Xids(entries) => {
                let input = Value::from(entries.clone()).to_string();
                let mut xids = BTreeSet::new();
                for entry in &entries {
                    let xid = entry
                        .as_u64()
                        .with_context(|| error::InvalidNvidiaXidSnafu {
                            input: &input,
                            entry: entry.to_string(),
                        })?;
                    let xid = NonZeroU64::new(xid)
                        .context(error::NvidiaXidZeroSnafu { input: &input })?;
                    ensure!(
                        xids.insert(xid),
                        error::DuplicateNvidiaXidSnafu { input: &input, xid }
                    );
                }
                Ok(Self::Xids(xids))
            }
            NvidiaDisableHealthChecksInput::Other(value) => {
                error::InvalidNvidiaDisableHealthChecksTypeSnafu {
                    input: value.to_string(),
                }
                .fail()
            }
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NvidiaDeviceIdStrategy {
    Uuid,
    Index,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NvidiaDeviceListStrategy {
    Scalar(NvidiaDeviceListStrategyValues),
    Vector(Vec<NvidiaDeviceListStrategyValues>),
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NvidiaDeviceListStrategyValues {
    Envvar,
    VolumeMounts,
    CdiCri,
}

impl NvidiaDeviceListStrategy {
    pub fn iter(&self) -> Box<dyn Iterator<Item = &NvidiaDeviceListStrategyValues> + '_> {
        match self {
            Self::Scalar(inner) => Box::new(std::iter::once(inner)),
            Self::Vector(inner) => Box::new(inner.iter()),
        }
    }
}

impl IntoIterator for NvidiaDeviceListStrategy {
    type Item = NvidiaDeviceListStrategyValues;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Scalar(inner) => vec![inner],
            Self::Vector(inner) => inner,
        }
        .into_iter()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NvidiaDeviceSharingStrategy {
    None,
    TimeSlicing,
    Mps,
}

#[model(impl_default = true)]
pub struct NvidiaTimeSlicingSettings {
    replicas: BoundedI32<TIME_SLICING_REPLICAS_MIN, TIME_SLICING_REPLICAS_MAX>,
    rename_by_default: bool,
    fail_requests_greater_than_one: bool,
}

/// NvidiaMpsSettings contains the settings for NVIDIA Multi-Process Service (MPS) GPU sharing.
#[model(impl_default = true)]
pub struct NvidiaMpsSettings {
    replicas: BoundedI32<MPS_REPLICAS_MIN, MPS_REPLICAS_MAX>,
    rename_by_default: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum NvidiaDevicePartitioningStrategy {
    #[default]
    None,
    MIG,
}

#[model(impl_default = true)]
pub struct NvidiaMigSettings {
    profile: HashMap<NvidiaGpuModel, MigProfile>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct NvidiaGpuModel {
    inner: String,
}

lazy_static! {
    pub(crate) static ref NVIDIAGPU_NAME: Regex = Regex::new(r"^([a-z0-9]+).(\d+)gb$").unwrap();
}

impl TryFrom<&str> for NvidiaGpuModel {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "NvidiaGpuModel")?;
        ensure!(
            NVIDIAGPU_NAME.is_match(input),
            error::PatternSnafu {
                thing: "NVIDIA GPU Model",
                pattern: NVIDIAGPU_NAME.clone(),
                input
            }
        );

        Ok(NvidiaGpuModel {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(NvidiaGpuModel, "NvidiaGpuModel");

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct MigProfile {
    inner: String,
}

lazy_static! {
    pub(crate) static ref MIGPROFILE_NAME: Regex = Regex::new(r"^[0-9]g\.\d+gb$").unwrap();
}

impl TryFrom<&str> for MigProfile {
    type Error = error::Error;

    fn try_from(input: &str) -> Result<Self, Self::Error> {
        crate::reject_control_chars(input, "MigProfile")?;
        let slice_format = matches!(input, "1" | "2" | "3" | "4" | "7");

        ensure!(
            slice_format | MIGPROFILE_NAME.is_match(input),
            error::PatternSnafu {
                thing: "MIG Profile",
                pattern: MIGPROFILE_NAME.clone(),
                input
            }
        );

        Ok(MigProfile {
            inner: input.to_string(),
        })
    }
}

string_impls_for!(MigProfile, "MigProfile");

// =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=   =^..^=

/// DranetAdvertisedDevices selects which network devices the network DRA driver
/// (DRANET) advertises as allocatable. `efa` advertises only Elastic Fabric
/// Adapter devices.
#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DranetAdvertisedDevices {
    Efa,
}

#[cfg(test)]
mod test_dranet_advertised_devices {
    use super::*;

    #[test]
    fn advertised_devices_efa() {
        let json = r#""efa""#;
        let value: DranetAdvertisedDevices = serde_json::from_str(json).unwrap();
        assert_eq!(value, DranetAdvertisedDevices::Efa);
        assert_eq!(serde_json::to_string(&value).unwrap(), json);
    }

    #[test]
    fn advertised_devices_invalid() {
        assert!(serde_json::from_str::<DranetAdvertisedDevices>(r#""all""#).is_err());
        assert!(serde_json::from_str::<DranetAdvertisedDevices>(r#""ena""#).is_err());
    }
}

#[cfg(test)]
mod test_nvidia_device_plugins {
    use super::*;
    use test_case::test_case;

    fn helper_with_device_list_strategy(
        device_list_strategy: Option<NvidiaDeviceListStrategy>,
    ) -> NvidiaDevicePluginSettings {
        NvidiaDevicePluginSettings {
            device_list_strategy,
            ..NvidiaDevicePluginSettings::default()
        }
    }

    #[test]
    fn nvidia_device_plugin_enabled_true() {
        let json = r#"{"enabled": true}"#;
        let settings: NvidiaDevicePluginSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.enabled, Some(true));
    }

    #[test]
    fn nvidia_device_plugin_enabled_false() {
        let json = r#"{"enabled": false}"#;
        let settings: NvidiaDevicePluginSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.enabled, Some(false));
    }

    #[test]
    fn nvidia_device_plugin_enabled_absent() {
        let json = r#"{}"#;
        let settings: NvidiaDevicePluginSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.enabled, None);
    }

    fn xid_set(xids: &[u64]) -> BTreeSet<NonZeroU64> {
        xids.iter()
            .map(|xid| NonZeroU64::new(*xid).unwrap())
            .collect()
    }

    fn parse_disable_health_checks(value: &str) -> Result<NvidiaDevicePluginSettings, String> {
        serde_json::from_str(&format!(r#"{{"disable-health-checks":{value}}}"#))
            .map_err(|e| e.to_string())
    }

    #[test_case(r#""all""#; "lowercase")]
    #[test_case(r#""ALL""#; "uppercase")]
    #[test_case(r#"" All ""#; "mixed case with spaces")]
    #[test_case(r#""\tall\n""#; "tab and newline")]
    fn disable_health_checks_all(value: &str) {
        let settings = parse_disable_health_checks(value).unwrap();
        assert_eq!(
            settings.disable_health_checks,
            Some(NvidiaDisableHealthChecks::All)
        );
        assert_eq!(
            serde_json::to_string(&settings).unwrap(),
            r#"{"disable-health-checks":"all"}"#
        );
    }

    #[test_case(r#""""#; "empty string")]
    #[test_case(r#""  ""#; "whitespace string")]
    #[test_case("[]"; "empty list")]
    fn disable_health_checks_restores_default(value: &str) {
        let settings = parse_disable_health_checks(value).unwrap();
        assert_eq!(
            settings.disable_health_checks,
            Some(NvidiaDisableHealthChecks::Xids(BTreeSet::new()))
        );
        assert_eq!(
            serde_json::to_string(&settings).unwrap(),
            r#"{"disable-health-checks":[]}"#
        );
    }

    #[test_case("[94]", &[94]; "single xid")]
    #[test_case("[94,119]", &[94, 119]; "two xids")]
    #[test_case("[13,31,43,45,68,109]", &[13, 31, 43, 45, 68, 109]; "plugin built-in xids")]
    #[test_case("[18446744073709551615]", &[u64::MAX]; "u64 max")]
    fn disable_health_checks_xid_list(value: &str, xids: &[u64]) {
        let settings = parse_disable_health_checks(value).unwrap();
        assert_eq!(
            settings.disable_health_checks,
            Some(NvidiaDisableHealthChecks::Xids(xid_set(xids)))
        );
        let written = serde_json::to_string(&settings).unwrap();
        let read_back: NvidiaDevicePluginSettings = serde_json::from_str(&written).unwrap();
        assert_eq!(read_back, settings);
    }

    #[test_case(r#"{}"#; "absent")]
    #[test_case(r#"{"disable-health-checks":null}"#; "null")]
    fn disable_health_checks_unset(json: &str) {
        let settings: NvidiaDevicePluginSettings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.disable_health_checks, None);
        assert_eq!(serde_json::to_string(&settings).unwrap(), "{}");
    }

    // TOML reports every integer as i64.
    #[test_case(94; "positive")]
    #[test_case(-94; "negative")]
    fn disable_health_checks_rejects_bare_i64(bare: i64) {
        use serde::de::value::{Error, I64Deserializer};
        use serde::de::IntoDeserializer;

        let deserializer: I64Deserializer<Error> = bare.into_deserializer();
        let err = NvidiaDisableHealthChecks::deserialize(deserializer).unwrap_err();
        assert!(err.to_string().contains("invalid type"), "{err}");
    }

    // TOML reports every integer as i64.
    #[test_case(vec![94], &[94]; "single xid")]
    #[test_case(vec![94, 119], &[94, 119]; "two xids")]
    fn disable_health_checks_accepts_i64_list(input: Vec<i64>, xids: &[u64]) {
        use serde::de::value::{Error, SeqDeserializer};
        use serde::de::IntoDeserializer;

        let list: SeqDeserializer<_, Error> = input.into_deserializer();
        assert_eq!(
            NvidiaDisableHealthChecks::deserialize(list).unwrap(),
            NvidiaDisableHealthChecks::Xids(xid_set(xids))
        );
    }

    // Strings other than "all" and "".
    #[test_case(r#""94""#; "xid as string")]
    #[test_case(r#""94,119""#; "comma separated string")]
    #[test_case(r#""none""#; "none keyword")]
    #[test_case(r#""xids""#; "upstream xids alias")]
    #[test_case(r#""all,94""#; "all combined with xid")]
    // Lists that break the rules.
    #[test_case("[0]"; "xid zero")]
    #[test_case("[94,0]"; "xid zero in list")]
    #[test_case("[94,94]"; "duplicate xid")]
    #[test_case(r#"["94"]"#; "string entry")]
    #[test_case("[-94]"; "negative entry")]
    #[test_case("[94.5]"; "decimal entry")]
    #[test_case("[18446744073709551616]"; "entry over u64 max")]
    #[test_case("[true]"; "boolean entry")]
    #[test_case("[[94]]"; "nested list entry")]
    // Not a string or a list.
    #[test_case("94"; "bare number")]
    #[test_case("-94"; "negative number")]
    #[test_case("94.5"; "decimal")]
    #[test_case("true"; "boolean")]
    #[test_case(r#"{"xid":94}"#; "map")]
    fn disable_health_checks_rejected(value: &str) {
        let err = parse_disable_health_checks(value).unwrap_err();
        assert!(
            err.contains(error::NVIDIA_DISABLE_HEALTH_CHECKS_INVALID)
                && err.contains(error::NVIDIA_DISABLE_HEALTH_CHECKS_ACCEPTED_VALUES),
            "{value}: {err}"
        );
    }

    #[test]
    fn valid_gpu_model() {
        for ok in &[
            "a100.40gb",
            "a100.80gb",
            "h100.80gb",
            "h100.141gb",
            "rtxpro6000.98gb",
        ] {
            assert!(NvidiaGpuModel::try_from(*ok).is_ok());
        }
    }

    #[test]
    fn invalid_gpu_model() {
        assert!(NvidiaGpuModel::try_from("invalid").is_err());
        assert!(NvidiaGpuModel::try_from("1000").is_err());
        assert!(NvidiaGpuModel::try_from("A100.40GB").is_err());
        assert!(NvidiaGpuModel::try_from("a100.40").is_err());
    }

    #[test]
    fn valid_mig_profile() {
        for ok in &[
            "1g.5gb", "2g.10gb", "3g.20gb", "7g.40gb", "1g.10gb", "1g.20gb", "2g.20gb", "3g.40gb",
            "7g.80gb", "1g.18gb", "1g.35gb", "2g.35gb", "3g.71gb", "7g.141gb", "1", "2", "3", "4",
            "7",
        ] {
            assert!(MigProfile::try_from(*ok).is_ok());
        }
    }

    #[test]
    fn invalid_mig_profile() {
        assert!(MigProfile::try_from("invalid").is_err());
        assert!(MigProfile::try_from("1000").is_err());
        assert!(MigProfile::try_from("5").is_err());
        assert!(MigProfile::try_from("10g.100GB").is_err());
        assert!(MigProfile::try_from("1g.10GB").is_err());
        assert!(MigProfile::try_from("1g10gb").is_err());
        assert!(MigProfile::try_from("g.10gb").is_err());
        assert!(MigProfile::try_from("1g.gb").is_err());
    }

    #[test]
    fn test_serde_nvidia_device_plugins() {
        let test_json = r#"{"pass-device-specs":false,"device-id-strategy":"uuid","device-list-strategy":"envvar"}"#;
        let nvidia_device_plugins: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json).unwrap();
        assert_eq!(
            nvidia_device_plugins,
            NvidiaDevicePluginSettings {
                enabled: None,
                pass_device_specs: Some(false),
                device_id_strategy: Some(NvidiaDeviceIdStrategy::Uuid),
                device_list_strategy: Some(NvidiaDeviceListStrategy::Scalar(
                    NvidiaDeviceListStrategyValues::Envvar
                ),),
                device_sharing_strategy: None,
                time_slicing: None,
                mps: None,
                device_partitioning_strategy: None,
                mig: None,
                disable_health_checks: None,
            }
        );
        let results = serde_json::to_string(&nvidia_device_plugins).unwrap();
        assert_eq!(results, test_json);
    }

    #[test]
    fn test_serde_nvidia_device_plugins_with_time_slicing() {
        let test_json = r#"{"pass-device-specs":false,"device-id-strategy":"uuid","device-list-strategy":"envvar","device-sharing-strategy":"time-slicing"}"#;
        let nvidia_device_plugins: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json).unwrap();
        assert_eq!(
            nvidia_device_plugins,
            NvidiaDevicePluginSettings {
                enabled: None,
                pass_device_specs: Some(false),
                device_id_strategy: Some(NvidiaDeviceIdStrategy::Uuid),
                device_list_strategy: Some(NvidiaDeviceListStrategy::Scalar(
                    NvidiaDeviceListStrategyValues::Envvar
                ),),
                device_sharing_strategy: Some(NvidiaDeviceSharingStrategy::TimeSlicing),
                time_slicing: None,
                mps: None,
                device_partitioning_strategy: None,
                mig: None,
                disable_health_checks: None,
            }
        );

        let results = serde_json::to_string(&nvidia_device_plugins).unwrap();
        assert_eq!(results, test_json);
    }

    #[test]
    fn test_invalid_time_slicing_replicas() {
        let test_json = r#"{"pass-device-specs":false,"device-id-strategy":"uuid","device-list-strategy":"envvar","device-sharing-strategy":"time-slicing","time-slicing":{"replicas":0}}"#;
        let result: Result<NvidiaDevicePluginSettings, _> = serde_json::from_str(test_json);
        assert!(result.is_err(), "The JSON should not be parsed successfully as it contains an invalid value for 'replicas'.");
    }

    #[test]
    fn test_serde_nvidia_device_plugins_with_mig() {
        let test_json = r#"{"pass-device-specs":false,"device-id-strategy":"uuid","device-list-strategy":"envvar","device-partitioning-strategy":"mig"}"#;
        let nvidia_device_plugins: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json).unwrap();
        assert_eq!(
            nvidia_device_plugins,
            NvidiaDevicePluginSettings {
                enabled: None,
                pass_device_specs: Some(false),
                device_id_strategy: Some(NvidiaDeviceIdStrategy::Uuid),
                device_list_strategy: Some(NvidiaDeviceListStrategy::Scalar(
                    NvidiaDeviceListStrategyValues::Envvar
                ),),
                device_sharing_strategy: None,
                time_slicing: None,
                mps: None,
                device_partitioning_strategy: Some(NvidiaDevicePartitioningStrategy::MIG),
                mig: None,
                disable_health_checks: None,
            }
        );

        let results = serde_json::to_string(&nvidia_device_plugins).unwrap();
        assert_eq!(results, test_json);
    }

    #[test]
    fn test_serde_nvidia_device_plugins_with_mig_profile() {
        let test_json = r#"{"pass-device-specs":false,"device-id-strategy":"uuid","device-list-strategy":"envvar","device-partitioning-strategy":"mig","mig":{"profile":{"a100.40gb":"1g.5gb"}}}"#;
        let nvidia_device_plugins: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json).unwrap();
        assert_eq!(
            nvidia_device_plugins,
            NvidiaDevicePluginSettings {
                enabled: None,
                pass_device_specs: Some(false),
                device_id_strategy: Some(NvidiaDeviceIdStrategy::Uuid),
                device_list_strategy: Some(NvidiaDeviceListStrategy::Scalar(
                    NvidiaDeviceListStrategyValues::Envvar
                ),),
                device_sharing_strategy: None,
                time_slicing: None,
                mps: None,
                device_partitioning_strategy: Some(NvidiaDevicePartitioningStrategy::MIG),
                mig: Some(NvidiaMigSettings {
                    profile: Some(HashMap::from([(
                        NvidiaGpuModel::try_from("a100.40gb").unwrap(),
                        MigProfile::try_from("1g.5gb").unwrap()
                    )]))
                }),
                disable_health_checks: None,
            }
        );

        let results = serde_json::to_string(&nvidia_device_plugins).unwrap();
        assert_eq!(results, test_json);
    }

    #[test]
    fn test_serde_nvidia_device_plugins_with_list_shape_nvidia_list_stradegy() {
        let test_json_1 = r#"{"device-list-strategy":["volume-mounts","envvar","cdi-cri"]}"#;
        let test_json_2 = r#"{"device-list-strategy":["volume-mounts","cdi-cri","envvar"]}"#;
        let test_json_3 = r#"{"device-list-strategy":["envvar","volume-mounts","cdi-cri"]}"#;
        let test_json_4 = r#"{"device-list-strategy":["envvar","cdi-cri","volume-mounts"]}"#;
        let test_json_5 = r#"{"device-list-strategy":["cdi-cri","volume-mounts","envvar"]}"#;
        let test_json_6 = r#"{"device-list-strategy":["cdi-cri","envvar","volume-mounts"]}"#;

        let device_plugins_1: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json_1).unwrap();
        assert_eq!(
            device_plugins_1,
            helper_with_device_list_strategy(Some(NvidiaDeviceListStrategy::Vector(vec![
                NvidiaDeviceListStrategyValues::VolumeMounts,
                NvidiaDeviceListStrategyValues::Envvar,
                NvidiaDeviceListStrategyValues::CdiCri,
            ])))
        );

        let device_plugins_2: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json_2).unwrap();
        assert_eq!(
            device_plugins_2,
            helper_with_device_list_strategy(Some(NvidiaDeviceListStrategy::Vector(vec![
                NvidiaDeviceListStrategyValues::VolumeMounts,
                NvidiaDeviceListStrategyValues::CdiCri,
                NvidiaDeviceListStrategyValues::Envvar,
            ]))),
        );

        let device_plugins_3: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json_3).unwrap();
        assert_eq!(
            device_plugins_3,
            helper_with_device_list_strategy(Some(NvidiaDeviceListStrategy::Vector(vec![
                NvidiaDeviceListStrategyValues::Envvar,
                NvidiaDeviceListStrategyValues::VolumeMounts,
                NvidiaDeviceListStrategyValues::CdiCri,
            ]))),
        );

        let device_plugins_4: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json_4).unwrap();
        assert_eq!(
            device_plugins_4,
            helper_with_device_list_strategy(Some(NvidiaDeviceListStrategy::Vector(vec![
                NvidiaDeviceListStrategyValues::Envvar,
                NvidiaDeviceListStrategyValues::CdiCri,
                NvidiaDeviceListStrategyValues::VolumeMounts,
            ]))),
        );

        let device_plugins_5: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json_5).unwrap();
        assert_eq!(
            device_plugins_5,
            helper_with_device_list_strategy(Some(NvidiaDeviceListStrategy::Vector(vec![
                NvidiaDeviceListStrategyValues::CdiCri,
                NvidiaDeviceListStrategyValues::VolumeMounts,
                NvidiaDeviceListStrategyValues::Envvar,
            ]))),
        );

        let device_plugins_6: NvidiaDevicePluginSettings =
            serde_json::from_str(test_json_6).unwrap();
        assert_eq!(
            device_plugins_6,
            helper_with_device_list_strategy(Some(NvidiaDeviceListStrategy::Vector(vec![
                NvidiaDeviceListStrategyValues::CdiCri,
                NvidiaDeviceListStrategyValues::Envvar,
                NvidiaDeviceListStrategyValues::VolumeMounts,
            ]))),
        );

        let results_1 = serde_json::to_string(&device_plugins_1).unwrap();
        let results_2 = serde_json::to_string(&device_plugins_2).unwrap();
        let results_3 = serde_json::to_string(&device_plugins_3).unwrap();
        let results_4 = serde_json::to_string(&device_plugins_4).unwrap();
        let results_5 = serde_json::to_string(&device_plugins_5).unwrap();
        let results_6 = serde_json::to_string(&device_plugins_6).unwrap();

        assert_eq!(results_1, test_json_1);
        assert_eq!(results_2, test_json_2);
        assert_eq!(results_3, test_json_3);
        assert_eq!(results_4, test_json_4);
        assert_eq!(results_5, test_json_5);
        assert_eq!(results_6, test_json_6);
    }

    #[test]
    fn test_sharing_strategy_accepts_mps() {
        let json = r#"{"device-sharing-strategy":"mps"}"#;
        let settings: NvidiaDevicePluginSettings = serde_json::from_str(json).unwrap();
        assert_eq!(
            settings.device_sharing_strategy,
            Some(NvidiaDeviceSharingStrategy::Mps)
        );
    }

    #[test]
    fn test_mps_replicas_valid_range() {
        for replicas in [2, 24, 48] {
            let json = format!(r#"{{"mps":{{"replicas":{}}}}}"#, replicas);
            let settings: NvidiaDevicePluginSettings = serde_json::from_str(&json).unwrap();
            let actual = settings
                .mps
                .as_ref()
                .unwrap()
                .replicas
                .as_ref()
                .unwrap()
                .get();
            assert_eq!(actual, replicas);
        }
    }

    #[test]
    fn test_mps_replicas_rejects_out_of_range() {
        for replicas in [0, 1, -1, 49] {
            let json = format!(r#"{{"mps":{{"replicas":{}}}}}"#, replicas);
            let result: Result<NvidiaDevicePluginSettings, _> = serde_json::from_str(&json);
            assert!(result.is_err(), "replicas={} should be rejected", replicas);
        }
    }
}
