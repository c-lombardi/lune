use std::collections::VecDeque;

use super::write::Write;

#[derive(Default)]
pub(crate) struct Lanes {
    pub(crate) urgent: VecDeque<Write>,
    pub(crate) bulk: VecDeque<Write>,
    pub(crate) closed: bool,
}
