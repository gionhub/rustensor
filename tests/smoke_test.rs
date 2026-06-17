use rustensor::crate_name;

#[test]
fn smoke_test_crate_loads() {
    assert_eq!(crate_name(), "rustensor");
}
