use std::io;

pub(super) type Step<'a> = (&'a str, &'a dyn Fn() -> io::Result<()>);
