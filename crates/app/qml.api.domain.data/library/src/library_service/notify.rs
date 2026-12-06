use std::sync::Arc;

use super::update::Update;

pub(crate) type Notify = Arc<dyn Fn(Update) + Send + Sync>;
