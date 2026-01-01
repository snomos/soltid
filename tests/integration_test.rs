use chrono::{Timelike, Utc};
use lokaltid::{calculate_solar_time, BoundingBox, Coordinate, DMS};

#[test]
fn test_bergen_solar_time() {
    // Bergen, Norway: 60°23'34.76"N, 5°19'24"E
    let bergen = Coordinate::new(60.39299, 5.323333);
    let utc_noon = Utc::now()
        .with_hour(12)
        .unwrap()
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let solar_time = calculate_solar_time(&bergen, utc_noon);

    // Bergen is at 5.323333° E, so solar noon should be after UTC noon
    // Expected offset: 5.323333 / 15 * 3600 ≈ 1277.6 seconds ≈ 21.29 minutes
    assert!(
        (solar_time.offset_seconds - 1277.6).abs() < 0.1,
        "Expected offset ~1277.6 seconds, got {}",
        solar_time.offset_seconds
    );

    // Solar time at UTC noon should be approximately 12:21:17
    assert_eq!(solar_time.time.hour(), 12);
    assert_eq!(solar_time.time.minute(), 21);
    assert!(
        (solar_time.time.second() as i64 - 17).abs() <= 1,
        "Expected seconds ~17, got {}",
        solar_time.time.second()
    );
}

#[test]
fn test_oslo_solar_time() {
    // Oslo, Norway: approximately 59.9139°N, 10.7522°E
    let oslo = Coordinate::new(59.9139, 10.7522);
    let utc_noon = Utc::now()
        .with_hour(12)
        .unwrap()
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let solar_time = calculate_solar_time(&oslo, utc_noon);

    // Expected offset: 10.7522 / 15 * 3600 ≈ 2580.5 seconds ≈ 43 minutes
    assert!(
        (solar_time.offset_seconds - 2580.5).abs() < 0.1,
        "Expected offset ~2580.5 seconds, got {}",
        solar_time.offset_seconds
    );
}

#[test]
fn test_precision_with_dms() {
    // Test that DMS coordinates maintain precision
    let lat_dms = DMS::new(60, 23, 34.76);
    let lon_dms = DMS::new(5, 19, 24.0);
    let coord = Coordinate::from_dms(lat_dms, lon_dms);

    let utc_noon = Utc::now()
        .with_hour(12)
        .unwrap()
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let solar_time = calculate_solar_time(&coord, utc_noon);

    // Verify that we get the expected offset based on the precise longitude
    let expected_offset = coord.longitude * 240.0;
    assert!(
        (solar_time.offset_seconds - expected_offset).abs() < 0.001,
        "Expected offset {}, got {}",
        expected_offset,
        solar_time.offset_seconds
    );
}

#[test]
fn test_negative_longitude() {
    // Test western hemisphere (negative longitude)
    // New York: approximately 40.7128°N, 74.0060°W
    let new_york = Coordinate::new(40.7128, -74.0060);
    let utc_time = Utc::now()
        .with_hour(17)
        .unwrap()
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let solar_time = calculate_solar_time(&new_york, utc_time);

    // Western longitude should give negative offset
    assert!(
        solar_time.offset_seconds < 0.0,
        "Western longitude should give negative offset"
    );

    // Expected offset: -74.0060 * 240 ≈ -17761.44 seconds
    assert!(
        (solar_time.offset_seconds + 17761.44).abs() < 0.1,
        "Expected offset ~-17761.44 seconds, got {}",
        solar_time.offset_seconds
    );
}

#[test]
fn test_bounding_box() {
    // Test that bounding box uses center point correctly
    let bbox = BoundingBox::new(59.0, 4.0, 61.0, 6.0);
    let center = bbox.center();

    assert_eq!(center.latitude, 60.0);
    assert_eq!(center.longitude, 5.0);

    let utc_noon = Utc::now()
        .with_hour(12)
        .unwrap()
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let solar_time = calculate_solar_time(&center, utc_noon);

    // Expected offset for 5° E: 5 * 240 = 1200 seconds = 20 minutes
    assert_eq!(solar_time.offset_seconds, 1200.0);
}

#[test]
fn test_extreme_precision() {
    // Test with coordinates that differ by only arc seconds
    let coord1 = Coordinate::new(60.0, 5.0);
    let coord2 = Coordinate::new(60.0, 5.0 + 1.0 / 3600.0); // 1 arc second difference

    let utc_time = Utc::now()
        .with_hour(12)
        .unwrap()
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let solar_time1 = calculate_solar_time(&coord1, utc_time);
    let solar_time2 = calculate_solar_time(&coord2, utc_time);

    // 1 arc second difference should give approximately 1/15 second time difference
    let time_diff = (solar_time2.offset_seconds - solar_time1.offset_seconds).abs();
    let expected_diff = 1.0 / 15.0; // approximately 0.0667 seconds

    assert!(
        (time_diff - expected_diff).abs() < 0.001,
        "Expected time difference ~{} seconds, got {}",
        expected_diff,
        time_diff
    );
}

#[test]
fn test_offset_string_formatting() {
    let bergen = Coordinate::new(60.39299, 5.323333);
    let utc_noon = Utc::now()
        .with_hour(12)
        .unwrap()
        .with_minute(0)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    let solar_time = calculate_solar_time(&bergen, utc_noon);
    let offset_str = solar_time.offset_string();

    // Should be formatted as +HH:MM:SS.SSS
    assert!(offset_str.starts_with('+'));
    assert!(offset_str.contains(':'));

    // For Bergen, should be approximately +00:21:17.600
    assert!(
        offset_str.starts_with("+00:21:1"),
        "Expected offset string to start with +00:21:1, got {}",
        offset_str
    );
}

#[test]
fn test_greenwich_meridian() {
    // Test that 0° longitude gives 0 offset
    let greenwich = Coordinate::new(51.4778, 0.0);
    let utc_time = Utc::now();

    let solar_time = calculate_solar_time(&greenwich, utc_time);

    assert_eq!(solar_time.offset_seconds, 0.0);
    assert_eq!(solar_time.time, utc_time);
    assert_eq!(solar_time.offset_string(), "+00:00:00.000");
}
