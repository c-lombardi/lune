use std::sync::Arc;

use super::{ReplayGain, Unity};
use crate::Settings;
use crate::contracts::GainSource;

/// [`Unity`] with ReplayGain off, else [`ReplayGain`].
pub fn gain_source(settings: &Settings) -> Arc<dyn GainSource> {
    match settings.replaygain.preferred() {
        None => Arc::new(Unity),
        Some(preferred) => Arc::new(ReplayGain {
            preferred,
            preamp_db: settings.replaygain_preamp_db,
            untagged_db: settings.replaygain_untagged_db,
        }),
    }
}
