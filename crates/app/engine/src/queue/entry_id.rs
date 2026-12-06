/// Identifies one slot in the queue. The same track can appear in the queue
/// more than once, each time with its own `EntryId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryId(pub u64);
