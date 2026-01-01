use lokaltid::{calculate_solar_time_for_location, calculate_solar_time_now};

#[test]
fn test_mobile_api_basic() {
    // Bergen coordinates
    let latitude = 60.39299;
    let longitude = 5.323333;
    
    // Test with specific timestamp (2026-01-01 12:00:00 UTC)
    let unix_timestamp = 1735732800;
    
    let result = calculate_solar_time_for_location(latitude, longitude, unix_timestamp);
    assert!(result.is_ok());
    
    let solar_time = result.unwrap();
    
    // Check that all fields are populated
    assert!(!solar_time.time_string.is_empty());
    assert!(solar_time.offset_seconds > 0.0); // Bergen is east, so positive offset
    assert!(solar_time.offset_minutes > 0.0);
    assert!(solar_time.offset_hours > 0.0);
    assert!(!solar_time.offset_formatted.is_empty());
    assert!(solar_time.unix_timestamp > 0);
    
    // Bergen should have approximately 21 minutes offset
    assert!((solar_time.offset_minutes - 21.29).abs() < 0.01);
}

#[test]
fn test_mobile_api_invalid_coordinates() {
    // Test with invalid latitude
    let result = calculate_solar_time_for_location(91.0, 0.0, 0);
    assert!(result.is_err());
    
    // Test with invalid longitude
    let result = calculate_solar_time_for_location(0.0, 181.0, 0);
    assert!(result.is_err());
}

#[test]
fn test_mobile_api_now() {
    let latitude = 60.39299;
    let longitude = 5.323333;
    
    let result = calculate_solar_time_now(latitude, longitude);
    assert!(result.is_ok());
    
    let solar_time = result.unwrap();
    assert!(!solar_time.time_string.is_empty());
}

#[test]
fn test_mobile_api_greenwich() {
    // Greenwich: 0° longitude should have 0 offset
    let latitude = 51.4778;
    let longitude = 0.0;
    let unix_timestamp = 1735732800;
    
    let result = calculate_solar_time_for_location(latitude, longitude, unix_timestamp);
    assert!(result.is_ok());
    
    let solar_time = result.unwrap();
    assert_eq!(solar_time.offset_seconds, 0.0);
    assert_eq!(solar_time.offset_minutes, 0.0);
    assert_eq!(solar_time.offset_hours, 0.0);
}

#[test]
fn test_mobile_api_western_hemisphere() {
    // New York: negative longitude should give negative offset
    let latitude = 40.7128;
    let longitude = -74.0060;
    let unix_timestamp = 1735732800;
    
    let result = calculate_solar_time_for_location(latitude, longitude, unix_timestamp);
    assert!(result.is_ok());
    
    let solar_time = result.unwrap();
    assert!(solar_time.offset_seconds < 0.0);
    assert!(solar_time.offset_minutes < 0.0);
    assert!(solar_time.offset_hours < 0.0);
}
