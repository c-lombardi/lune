//! The `Columns` singleton's bridge: it hands QML the table the
//! [`api_columns`] API builds from the domain, as the `QVariant` maps
//! `Columns.qml` reads.
//!
//! Which columns exist, their order and their widths are not here: they are
//! in `crates/app/qml.api.domain/columns`. This module builds the API once and
//! converts its values, and `WindowLayout` asks the same domain to size them.

use std::sync::OnceLock;

use api_columns::Columns;
use api_columns_contracts::{ColumnView, ColumnsApi};
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QStringList, QVariant};
use domain_columns::StandardColumnsDomain;

use crate::transport::contract::columns::qobject;

static COLUMNS: OnceLock<Columns> = OnceLock::new();

/// The columns' API, built once: it holds no state.
fn columns() -> &'static Columns {
    COLUMNS.get_or_init(|| Columns::new(Box::new(StandardColumnsDomain)))
}

pub struct ColumnsRust {
    pub(crate) all: QList<QVariant>,
    pub(crate) hideable: QList<QVariant>,
    pub(crate) spacing: f64,
}

impl Default for ColumnsRust {
    fn default() -> Self {
        Self {
            all: entries(columns().all()),
            hideable: entries(columns().hideable()),
            spacing: columns().spacing(),
        }
    }
}

impl qobject::Columns {
    pub(crate) fn shown(&self, hidden: &QStringList) -> QList<QVariant> {
        let hidden: Vec<String> = hidden.iter().map(ToString::to_string).collect();
        entries(columns().shown(&hidden))
    }
}

fn entries(views: Vec<ColumnView>) -> QList<QVariant> {
    views.iter().map(view_entry).collect()
}

/// The `QVariant` object QML reads for `view`: the contract's fields as the
/// keys `Columns.qml` expects.
fn view_entry(view: &ColumnView) -> QVariant {
    let mut entry = QMap::<QMapPair_QString_QVariant>::default();
    let mut insert = |key: &str, value: QVariant| entry.insert(QString::from(key), value);
    insert("id", QVariant::from(&QString::from(view.id.as_str())));
    insert("title", QVariant::from(&QString::from(view.title.as_str())));
    insert(
        "menuTitle",
        QVariant::from(&QString::from(view.menu_title.as_str())),
    );
    insert("alignRight", QVariant::from(&view.align_right));
    insert("marksPlaying", QVariant::from(&view.marks_playing));
    insert("primary", QVariant::from(&view.primary));
    insert("hideable", QVariant::from(&view.hideable));
    QVariant::from(&entry)
}
