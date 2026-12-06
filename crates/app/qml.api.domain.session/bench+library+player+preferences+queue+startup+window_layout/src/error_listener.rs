pub(crate) type ErrorListener = Box<dyn Fn(&str) + Send>;
