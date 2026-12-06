//! The Files Not Added list: what the scans saw but didn't add, with why.

use std::pin::Pin;
use std::sync::Arc;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QModelIndex, QVariant};
use lune_core::{LeftOut, LeftOutReason};

use crate::api::domain::session::{self, Change};
use crate::models::list_model::{self, Role, text};
use crate::qml::left_out::qobject;

const ROLES: &[Role<LeftOut>] = &[
    ("path", |f| text(&f.path.display().to_string())),
    ("reason", |f| text(&reason(&f.reason))),
];

#[derive(Default)]
pub struct LeftOutModelRust {
    files: Arc<Vec<LeftOut>>,
}

impl cxx_qt::Initialize for qobject::LeftOutModel {
    fn initialize(self: Pin<&mut Self>) {
        session::on_change(self.qt_thread(), Change::LeftOut, Self::refresh);
    }
}

impl qobject::LeftOutModel {
    fn refresh(mut self: Pin<&mut Self>) {
        let files = session::left_out();
        self.as_mut().begin_reset_model();
        self.as_mut().rust_mut().files = files;
        self.as_mut().end_reset_model();
    }

    pub(crate) fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        list_model::data(ROLES, list_model::item(&self.files, index.row()), role)
    }

    pub(crate) fn row_count(&self, parent: &QModelIndex) -> i32 {
        list_model::row_count(self.files.len(), parent)
    }

    pub(crate) fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        list_model::role_names(ROLES)
    }
}

fn reason(reason: &LeftOutReason) -> String {
    match reason {
        LeftOutReason::Tags(cause) => format!("Tags couldn't be read: {cause}"),
        LeftOutReason::Link => "Linked file; links aren't followed".to_owned(),
        LeftOutReason::NonUtf8Name => "Name isn't valid UTF-8".to_owned(),
        LeftOutReason::Unreadable(cause) => format!("Couldn't be opened: {cause}"),
        LeftOutReason::UnsupportedCodec(codec) => {
            format!("Can't be played: {codec} isn't supported")
        }
    }
}

#[cfg(test)]
#[path = "../tests/models/left_out_test.rs"]
mod tests;
