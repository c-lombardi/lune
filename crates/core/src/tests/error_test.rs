use super::*;

#[test]
fn guarded_turns_only_a_panic_into_the_given_error() {
    let path = Path::new("a.flac");
    assert!(matches!(
        guarded(path, CoreError::TagPanic, || Ok(1)),
        Ok(1)
    ));
    assert!(matches!(
        guarded::<()>(path, CoreError::TagPanic, || Err(CoreError::NoHomeDir)),
        Err(CoreError::NoHomeDir)
    ));
    for on_panic in [CoreError::TagPanic, CoreError::ImagePanic] {
        let result = guarded::<()>(path, on_panic, || panic!("simulated parser bug"));
        assert_eq!(
            result.unwrap_err().to_string(),
            on_panic(path.into()).to_string()
        );
    }
}
