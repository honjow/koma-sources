#[path = "../src/dates.rs"]
mod dates;
#[test]
fn leap_boundaries_and_complete_daily_archive() {
    let xs = dates::range("2008-02-28", "2008-03-02").unwrap();
    assert_eq!(xs, ["2008-02-28", "2008-02-29", "2008-03-01"]);
    assert_eq!(dates::range("2000-06-12", "2001-11-11").unwrap().len(), 517);
    assert_eq!(
        dates::range("2019-06-16", "2020-07-25")
            .unwrap()
            .last()
            .unwrap(),
        "2020-07-24"
    );
}
#[test]
fn invalid_and_reversed_ranges_are_rejected() {
    assert!(dates::parse("2019-02-29").is_none());
    assert!(dates::parse("2020-13-01").is_none());
    assert!(dates::range("2020-07-25", "2020-07-24").is_none());
    assert!(dates::parse("2020-00-01").is_none());
}
