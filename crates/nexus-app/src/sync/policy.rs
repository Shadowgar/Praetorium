//! Application approval and scoped sharing grants for each independent upload service.

use super::{Accounts, EdsmCredentials, InaraCredentials, UplinkConfig, secrets};
use nexus_uplink::{ServiceStatus, UplinkStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Approval {
    ProviderHold,
    Approved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UploadService {
    Eddn,
    Edsm,
    Inara,
    Edastro,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UploadState {
    Isolated,
    Unavailable,
    AwaitingApplicationApproval,
    Disabled,
    MissingCommander,
    MissingKey,
    UnreadableKey,
    AwaitingConsent,
    Paused,
    Ready,
    Connecting,
    Active,
    Failed,
}

/// Presentation only. Keep the primary badge while explaining simultaneous holds.
pub(crate) struct ReportingStatus {
    pub primary: UploadState,
    pub restrictions: Vec<&'static str>,
    pub mode: OutboundMode,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum OutboundMode {
    Blocked,
    Suspended,
    TestOnly,
    Eligible,
}

impl OutboundMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Blocked => "Blocked",
            Self::Suspended => "Suspended",
            Self::TestOnly => "Test schemas only",
            Self::Eligible => "Eligible for live events",
        }
    }

    pub(super) fn discovery_answer(&self) -> &'static str {
        match self {
            Self::Blocked => "Outbound discovery reporting is currently blocked.",
            Self::Suspended => "Outbound discovery reporting is currently blocked while uploads are suspended.",
            Self::TestOnly => "Production discovery reporting is blocked. Only test schemas are available.",
            Self::Eligible => "Outbound discovery reporting is eligible for live events. This does not confirm delivery.",
        }
    }
}

impl Accounts {
    fn sharing_key(&self,service:UploadService,fid:&str,source:&str)->String {
        use sha2::{Sha256,Digest};
        let scope=match service {
            UploadService::Eddn=>self.eddn_test_mode.to_string(),
            UploadService::Edastro=>String::new(),
            UploadService::Edsm=>serde_json::to_string(&(&self.edsm_commander,&self.edsm_journal_commander,&self.edsm_api_key)).unwrap(),
            UploadService::Inara=>self.inara_api_key.clone(),
        };
        Sha256::digest(serde_json::to_vec(&("live-v1",service.name(),fid,source,scope)).unwrap()).iter().map(|b|format!("{b:02x}")).collect()
    }
    pub fn bind_sharing(&mut self,scope:Option<(&str,&str)>,edited:bool){
        for service in UploadService::ALL{
            let i=service as usize;
            let key=scope.filter(|(f,s)|!f.is_empty()&&!s.is_empty()).map(|(f,s)|self.sharing_key(service,f,s));
            if edited && let Some(key)=&key {
                // A key, mode or account edit must not resurrect the earlier grant on a later switch back.
                if !self.active_grants[i].is_empty() && self.sharing_grants.get(key)!=Some(&self.active_grants[i]){
                    self.sharing_grants.retain(|_,grant|grant!=&self.active_grants[i]);
                    self.upload_consent[i]=false;
                }
                if self.upload_consent[i] && service.preferred(self) && service.approval()==Approval::Approved{
                    self.sharing_grants.entry(key.clone()).or_insert_with(||format!("{}-{}",key,std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()));
                }else{self.sharing_grants.remove(key);}
            }
            self.active_grants[i]=key.and_then(|k|self.sharing_grants.get(&k)).cloned().unwrap_or_default();
            self.upload_consent[i]=!self.active_grants[i].is_empty() && service.preferred(self);
        }
    }
}

impl UploadService {
    pub(crate) const ALL: [Self; 4] = [Self::Eddn, Self::Edsm, Self::Inara, Self::Edastro];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Eddn => "EDDN",
            Self::Edsm => "EDSM",
            Self::Inara => "Inara",
            Self::Edastro => "EDAstro",
        }
    }

    /// Supported adapter contracts, independent of authorization and runtime health.
    pub(crate) fn capability(self) -> &'static str {
        match self {
            Self::Eddn => "Live schema uploads and separate incoming feed. Gateway acceptance cannot confirm downstream ingestion.",
            Self::Edsm => "Commander-bound live journal. Only an individual code 100 counts toward new acknowledgements.",
            Self::Inara => "Key profile check and commander updates. Application approval required.",
            Self::Edastro => "Filtered journal uploads. A positive batch reply confirms at least one event.",
        }
    }

    pub(crate) fn acknowledgement(self, count: u64) -> String {
        match self {
            Self::Eddn => format!("{count} gateway accepted"),
            Self::Edsm => format!("{count} individually acknowledged"),
            Self::Edastro if count > 0 => format!("At least {count} accepted"),
            _ => format!("{count} accepted"),
        }
    }

    pub(crate) fn approval(self) -> Approval {
        if crate::archive::source(self.name()).is_none(){return Approval::ProviderHold;}
        match self {
            Self::Inara=>Approval::ProviderHold,
            _=>Approval::Approved,
        }
    }

    fn preferred(self, acc: &Accounts) -> bool {
        match self {
            Self::Eddn => acc.eddn_upload,
            Self::Edsm => acc.edsm_enabled,
            Self::Inara => acc.inara_enabled,
            Self::Edastro => acc.edastro_enabled,
        }
    }

    pub(crate) fn consent(self, acc: &mut Accounts) -> &mut bool {
        &mut acc.upload_consent[self as usize]
    }

    pub(crate) fn pause(self, acc: &mut Accounts) -> &mut bool {
        match self {
            Self::Eddn => &mut acc.eddn_paused,
            Self::Edsm => &mut acc.edsm_paused,
            Self::Inara => &mut acc.inara_paused,
            Self::Edastro => &mut acc.edastro_paused,
        }
    }

    pub(crate) fn configured(self, cfg: &UplinkConfig) -> Option<bool> {
        match self {
            Self::Eddn => cfg.eddn.then_some(cfg.eddn_paused),
            Self::Edsm => cfg.edsm_credentials().map(|_| cfg.edsm_paused),
            Self::Inara => cfg.inara_credentials().map(|_| cfg.inara_paused),
            Self::Edastro => cfg.edastro.then_some(cfg.edastro_paused),
        }
    }

    pub(crate) fn transport(self, status: &UplinkStatus) -> &ServiceStatus {
        match self {
            Self::Eddn => &status.eddn,
            Self::Edsm => &status.edsm,
            Self::Inara => &status.inara,
            Self::Edastro => &status.edastro,
        }
    }

    // The toolbar takes only the first state. Keep credential checks lazy there.
    fn restrictions(
        self,
        acc: &Accounts,
        live: bool,
        isolated: bool,
        approval: Approval,
    ) -> impl Iterator<Item = (UploadState, &'static str)> {
        use UploadState::*;
        let session = if isolated {
            Some((Isolated, "This local-only session cannot upload."))
        } else {
            (!live).then_some((Unavailable, "No live commander session."))
        };
        let qualification = match approval {
            Approval::ProviderHold => Some((AwaitingApplicationApproval, "Inara must approve Praetorium before it can upload.")),
            Approval::Approved => None,
        };
        let preference = (!self.preferred(acc)).then_some((Disabled, "Outbound sharing is off."));
        let name = (self == Self::Edsm && acc.edsm_commander.trim().is_empty())
            .then_some((MissingCommander, "EDSM account name missing."));
        let key = match self {
            Self::Edsm => Some(acc.edsm_api_key.as_str()),
            Self::Inara => Some(acc.inara_api_key.as_str()),
            _ => None,
        };
        let credentials = key.into_iter().filter_map(|key| match secrets::status(key) {
            secrets::CredentialStatus::Missing => Some((MissingKey, "API key missing.")),
            secrets::CredentialStatus::Unreadable => Some((UnreadableKey, "Stored API key unreadable.")),
            secrets::CredentialStatus::Readable(_) => None,
        });
        let consent = (!acc.upload_consent[self as usize]).then_some((AwaitingConsent, "No consent for this commander and source."));
        let paused = match self {
            Self::Eddn => acc.eddn_paused,
            Self::Edsm => acc.edsm_paused,
            Self::Inara => acc.inara_paused,
            Self::Edastro => acc.edastro_paused,
        };
        [session, qualification, preference, name].into_iter().flatten()
            .chain(credentials)
            .chain(consent)
            .chain(paused.then_some((Paused, "Sharing is paused.")))
    }

    pub(crate) fn state(self, acc: &Accounts, live: bool, isolated: bool, status: &ServiceStatus) -> UploadState {
        self.restrictions(acc, live, isolated, self.approval())
            .next().map_or_else(|| transport_state(status), |(state, _)| state)
    }

    pub(crate) fn reporting_status(
        self,
        acc: &Accounts,
        live: bool,
        isolated: bool,
        status: &ServiceStatus,
        version: Option<&str>,
    ) -> ReportingStatus {
        self.status_with(acc, live, isolated, self.approval(), status, version)
    }

    pub(super) fn status_with(
        self,
        acc: &Accounts,
        live: bool,
        isolated: bool,
        approval: Approval,
        status: &ServiceStatus,
        version: Option<&str>,
    ) -> ReportingStatus {
        let mut primary = None;
        let mut paused = false;
        let mut restrictions = Vec::new();
        for (state, reason) in self.restrictions(acc, live, isolated, approval) {
            primary.get_or_insert(state);
            paused |= state == UploadState::Paused;
            restrictions.push(reason);
        }
        let mode = if status.paused.is_some() || paused {
            OutboundMode::Suspended
        } else if primary.is_some() || !status.enabled {
            OutboundMode::Blocked
        } else if self == Self::Eddn && (acc.eddn_test_mode || version.is_none_or(|v| {
            nexus_uplink::json::is_beta_version(v) || !nexus_uplink::json::game_major_version(v).is_some_and(|n| n >= 4)
        })) {
            OutboundMode::TestOnly
        } else {
            OutboundMode::Eligible
        };
        ReportingStatus { primary: primary.unwrap_or_else(|| transport_state(status)), restrictions, mode }
    }
}

fn transport_state(status: &ServiceStatus) -> UploadState {
    if status.last_error.is_some() && !status.recovered {
        UploadState::Failed
    } else if status.checking {
        UploadState::Connecting
    } else if status.last_success.is_some() || status.account.is_some() {
        UploadState::Active
    } else {
        UploadState::Ready
    }
}

pub(super) fn config_with(
    acc: &Accounts,
    approval: impl Fn(UploadService) -> Approval,
) -> UplinkConfig {
    let allowed = |service: UploadService| {
        approval(service) == Approval::Approved
            && service.preferred(acc)
            && acc.upload_consent[service as usize]
    };
    let inara = allowed(UploadService::Inara).then(|| InaraCredentials {
        api_key: secrets::open(&acc.inara_api_key),
    });
    let inara_profile_consent =
        inara.as_ref().is_some_and(|c| !c.api_key.trim().is_empty()) && acc.inara_profile_consent;
    UplinkConfig {
        grants: acc.active_grants.clone(),
        software_name: crate::identity::NAME.to_owned(),
        software_version: env!("CARGO_PKG_VERSION").to_owned(),
        eddn: allowed(UploadService::Eddn),
        eddn_qualified: approval(UploadService::Eddn) == Approval::Approved,
        eddn_test_mode: acc.eddn_test_mode,
        eddn_paused: acc.eddn_paused,
        edsm: allowed(UploadService::Edsm).then(|| EdsmCredentials {
            commander_name: acc.edsm_commander.trim().to_owned(),
            journal_commander: acc.edsm_journal_commander.trim().to_owned(),
            api_key: secrets::open(&acc.edsm_api_key),
        }),
        edsm_paused: acc.edsm_paused,
        inara,
        inara_paused: acc.inara_paused,
        inara_profile_consent,
        edastro: allowed(UploadService::Edastro),
        edastro_paused: acc.edastro_paused,
    }
}
