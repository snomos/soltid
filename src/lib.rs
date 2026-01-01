//! Lokaltid - A library for calculating solar time based on geographic coordinates
//!
//! This library calculates "solar time" - a time system where 12:00 noon always occurs
//! when the sun is due south (at the local meridian). This is different from standard
//! time zones which are fixed regions.
//!
//! # Examples
//!
//! ```
//! use lokaltid::{Coordinate, calculate_solar_time};
//! use chrono::Utc;
//!
//! let bergen = Coordinate::new(60.39299, 5.323333);
//! let solar_time = calculate_solar_time(&bergen, Utc::now());
//! ```

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a geographic coordinate with high precision
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinate {
    /// Latitude in decimal degrees (-90 to +90, negative is South)
    pub latitude: f64,
    /// Longitude in decimal degrees (-180 to +180, negative is West)
    pub longitude: f64,
}

impl Coordinate {
    /// Creates a new coordinate from decimal degrees
    ///
    /// # Arguments
    ///
    /// * `latitude` - Latitude in decimal degrees (-90 to +90)
    /// * `longitude` - Longitude in decimal degrees (-180 to +180)
    ///
    /// # Panics
    ///
    /// Panics if latitude or longitude are out of valid range
    pub fn new(latitude: f64, longitude: f64) -> Self {
        assert!(
            (-90.0..=90.0).contains(&latitude),
            "Latitude must be between -90 and +90 degrees"
        );
        assert!(
            (-180.0..=180.0).contains(&longitude),
            "Longitude must be between -180 and +180 degrees"
        );
        Self {
            latitude,
            longitude,
        }
    }

    /// Creates a coordinate from DMS (Degrees, Minutes, Seconds) format
    ///
    /// # Arguments
    ///
    /// * `lat_dms` - Latitude in DMS format
    /// * `lon_dms` - Longitude in DMS format
    pub fn from_dms(lat_dms: DMS, lon_dms: DMS) -> Self {
        Self::new(lat_dms.to_decimal(), lon_dms.to_decimal())
    }

    /// Converts the coordinate to DMS format
    pub fn to_dms(&self) -> (DMS, DMS) {
        (
            DMS::from_decimal(self.latitude),
            DMS::from_decimal(self.longitude),
        )
    }
}

impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (lat_dms, lon_dms) = self.to_dms();
        write!(f, "{}, {}", lat_dms, lon_dms)
    }
}

/// Represents a coordinate in Degrees, Minutes, Seconds format
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DMS {
    /// Degrees (includes sign for direction)
    pub degrees: i32,
    /// Minutes (0-59)
    pub minutes: u8,
    /// Seconds (0-59.999...)
    pub seconds: f64,
}

impl DMS {
    /// Creates a new DMS coordinate
    ///
    /// # Arguments
    ///
    /// * `degrees` - Degrees (negative for South/West)
    /// * `minutes` - Minutes (0-59)
    /// * `seconds` - Seconds (0-59.999...)
    pub fn new(degrees: i32, minutes: u8, seconds: f64) -> Self {
        assert!(minutes < 60, "Minutes must be less than 60");
        assert!(
            seconds >= 0.0 && seconds < 60.0,
            "Seconds must be between 0 and 60"
        );
        Self {
            degrees,
            minutes,
            seconds,
        }
    }

    /// Converts DMS to decimal degrees
    pub fn to_decimal(&self) -> f64 {
        let sign = if self.degrees < 0 { -1.0 } else { 1.0 };
        let abs_degrees = self.degrees.abs() as f64;
        let decimal = abs_degrees + (self.minutes as f64) / 60.0 + self.seconds / 3600.0;
        sign * decimal
    }

    /// Converts decimal degrees to DMS
    pub fn from_decimal(decimal: f64) -> Self {
        let sign = if decimal < 0.0 { -1 } else { 1 };
        let abs_decimal = decimal.abs();
        let degrees = abs_decimal.floor() as i32 * sign;
        let minutes_decimal = (abs_decimal - abs_decimal.floor()) * 60.0;
        let minutes = minutes_decimal.floor() as u8;
        let seconds = (minutes_decimal - minutes_decimal.floor()) * 60.0;
        Self::new(degrees, minutes, seconds)
    }

    /// Returns the direction character (N/S for latitude, E/W for longitude)
    pub fn direction_lat(&self) -> char {
        if self.degrees >= 0 {
            'N'
        } else {
            'S'
        }
    }

    pub fn direction_lon(&self) -> char {
        if self.degrees >= 0 {
            'E'
        } else {
            'W'
        }
    }
}

impl fmt::Display for DMS {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}°{:02}'{:06.3}\"",
            self.degrees.abs(),
            self.minutes,
            self.seconds
        )
    }
}

/// Represents an approximate location as a bounding box
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BoundingBox {
    pub min_lat: f64,
    pub min_lon: f64,
    pub max_lat: f64,
    pub max_lon: f64,
}

impl BoundingBox {
    /// Creates a new bounding box
    pub fn new(min_lat: f64, min_lon: f64, max_lat: f64, max_lon: f64) -> Self {
        assert!(min_lat <= max_lat, "min_lat must be <= max_lat");
        assert!(min_lon <= max_lon, "min_lon must be <= max_lon");
        Self {
            min_lat,
            min_lon,
            max_lat,
            max_lon,
        }
    }

    /// Returns the center point of the bounding box
    pub fn center(&self) -> Coordinate {
        Coordinate::new(
            (self.min_lat + self.max_lat) / 2.0,
            (self.min_lon + self.max_lon) / 2.0,
        )
    }
}

/// Represents solar time with timezone offset information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolarTime {
    /// The solar time
    pub time: DateTime<Utc>,
    /// Offset from UTC in seconds
    pub offset_seconds: f64,
    /// Original UTC time
    pub utc_time: DateTime<Utc>,
}

impl SolarTime {
    /// Returns the offset as a Duration (rounded to nearest millisecond)
    pub fn offset_duration(&self) -> Duration {
        Duration::milliseconds((self.offset_seconds * 1000.0).round() as i64)
    }

    /// Returns the offset in hours
    pub fn offset_hours(&self) -> f64 {
        self.offset_seconds / 3600.0
    }

    /// Returns the offset in minutes
    pub fn offset_minutes(&self) -> f64 {
        self.offset_seconds / 60.0
    }

    /// Formats the offset as +/-HH:MM:SS.SSS
    pub fn offset_string(&self) -> String {
        let sign = if self.offset_seconds >= 0.0 { "+" } else { "-" };
        let abs_seconds = self.offset_seconds.abs();
        let hours = (abs_seconds / 3600.0).floor() as i32;
        let minutes = ((abs_seconds % 3600.0) / 60.0).floor() as i32;
        let seconds = abs_seconds % 60.0;
        format!("{}{:02}:{:02}:{:06.3}", sign, hours, minutes, seconds)
    }
}

impl fmt::Display for SolarTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (offset: {})",
            self.time.format("%H:%M:%S%.3f"),
            self.offset_string()
        )
    }
}

/// Calculates solar time for a given coordinate and UTC time
///
/// Solar time is calculated such that 12:00 noon occurs when the sun is due south
/// (at the local meridian). The calculation is based purely on longitude:
///
/// - Each 15° of longitude represents 1 hour of time difference
/// - Each 1° of longitude represents 4 minutes of time difference
/// - Each 1' (arc minute) represents 4 seconds of time difference
/// - Each 1" (arc second) represents ~0.067 seconds of time difference
///
/// # Arguments
///
/// * `coordinate` - The geographic coordinate
/// * `utc_time` - The UTC time to convert
///
/// # Returns
///
/// A `SolarTime` struct containing the solar time and offset information
pub fn calculate_solar_time(coordinate: &Coordinate, utc_time: DateTime<Utc>) -> SolarTime {
    // Calculate the time offset based on longitude
    // Longitude is in degrees, and we need to convert to time offset
    // 360 degrees = 24 hours, so 15 degrees = 1 hour
    // Therefore: time_offset_hours = longitude / 15
    // Or in seconds: time_offset_seconds = longitude * 240 (since 3600 seconds / 15 degrees)
    let offset_seconds = coordinate.longitude * 240.0;

    // Apply the offset to UTC time
    let offset_duration = Duration::milliseconds((offset_seconds * 1000.0).round() as i64);
    let solar_time = utc_time + offset_duration;

    SolarTime {
        time: solar_time,
        offset_seconds,
        utc_time,
    }
}

/// Calculates solar time for an approximate location (bounding box)
///
/// Uses the center point of the bounding box for the calculation
pub fn calculate_solar_time_bbox(bbox: &BoundingBox, utc_time: DateTime<Utc>) -> SolarTime {
    let center = bbox.center();
    calculate_solar_time(&center, utc_time)
}

// ============================================================================
// Mobile FFI (Foreign Function Interface) for iOS and Android via uniffi
// ============================================================================

/// Mobile-friendly solar time result that can be easily used in Swift and Kotlin
#[derive(Debug, Clone)]
pub struct MobileSolarTime {
    /// Formatted time string (ISO 8601)
    pub time_string: String,
    /// Offset from UTC in seconds
    pub offset_seconds: f64,
    /// Offset from UTC in minutes
    pub offset_minutes: f64,
    /// Offset from UTC in hours
    pub offset_hours: f64,
    /// Formatted offset string (+/-HH:MM:SS.SSS)
    pub offset_formatted: String,
    /// Unix timestamp of the solar time
    pub unix_timestamp: i64,
}

/// Error type for mobile interface
#[derive(Debug, thiserror::Error)]
pub enum LokaltidError {
    #[error("Invalid coordinate: latitude must be -90 to +90, longitude must be -180 to +180")]
    InvalidCoordinate,
}

/// Calculate solar time for a given location and Unix timestamp
///
/// This function is designed to be called from mobile apps (iOS/Android).
/// The app should get GPS coordinates from the OS and pass them here.
///
/// # Arguments
/// * `latitude` - Latitude in decimal degrees (-90 to +90)
/// * `longitude` - Longitude in decimal degrees (-180 to +180)
/// * `unix_timestamp` - Unix timestamp in seconds (use current time from OS)
///
/// # Returns
/// * `MobileSolarTime` with all relevant information
///
/// # Example (from Swift)
/// ```swift
/// let location = locationManager.location
/// let timestamp = Int64(Date().timeIntervalSince1970)
/// let solarTime = calculateSolarTimeForLocation(
///     latitude: location.coordinate.latitude,
///     longitude: location.coordinate.longitude,
///     unixTimestamp: timestamp
/// )
/// print("Solar time: \(solarTime.timeString)")
/// ```
///
/// # Example (from Kotlin)
/// ```kotlin
/// val location = fusedLocationClient.lastLocation.await()
/// val timestamp = System.currentTimeMillis() / 1000
/// val solarTime = calculateSolarTimeForLocation(
///     latitude = location.latitude,
///     longitude = location.longitude,
///     unixTimestamp = timestamp
/// )
/// println("Solar time: ${solarTime.timeString}")
/// ```
pub fn calculate_solar_time_for_location(
    latitude: f64,
    longitude: f64,
    unix_timestamp: i64,
) -> Result<MobileSolarTime, LokaltidError> {
    // Validate coordinates
    if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
        return Err(LokaltidError::InvalidCoordinate);
    }

    let coord = Coordinate::new(latitude, longitude);
    let utc_time = DateTime::from_timestamp(unix_timestamp, 0)
        .ok_or(LokaltidError::InvalidCoordinate)?;

    let solar_time = calculate_solar_time(&coord, utc_time);

    Ok(MobileSolarTime {
        time_string: solar_time.time.to_rfc3339(),
        offset_seconds: solar_time.offset_seconds,
        offset_minutes: solar_time.offset_minutes(),
        offset_hours: solar_time.offset_hours(),
        offset_formatted: solar_time.offset_string(),
        unix_timestamp: solar_time.time.timestamp(),
    })
}

/// Calculate solar time for a given location using current time
///
/// This is a convenience function that uses the current system time.
///
/// # Arguments
/// * `latitude` - Latitude in decimal degrees (-90 to +90)
/// * `longitude` - Longitude in decimal degrees (-180 to +180)
pub fn calculate_solar_time_now(
    latitude: f64,
    longitude: f64,
) -> Result<MobileSolarTime, LokaltidError> {
    calculate_solar_time_for_location(latitude, longitude, Utc::now().timestamp())
}

// Generate the UniFFI scaffolding code
uniffi::include_scaffolding!("lokaltid");

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Timelike;

    #[test]
    fn test_coordinate_creation() {
        let coord = Coordinate::new(60.39299, 5.323333);
        assert_eq!(coord.latitude, 60.39299);
        assert_eq!(coord.longitude, 5.323333);
    }

    #[test]
    #[should_panic]
    fn test_invalid_latitude() {
        Coordinate::new(91.0, 0.0);
    }

    #[test]
    #[should_panic]
    fn test_invalid_longitude() {
        Coordinate::new(0.0, 181.0);
    }

    #[test]
    fn test_dms_conversion() {
        let dms = DMS::new(60, 23, 34.76);
        let decimal = dms.to_decimal();
        assert!((decimal - 60.39299).abs() < 0.00001);

        let dms2 = DMS::from_decimal(decimal);
        assert_eq!(dms2.degrees, 60);
        assert_eq!(dms2.minutes, 23);
        assert!((dms2.seconds - 34.76).abs() < 0.01);
    }

    #[test]
    fn test_coordinate_from_dms() {
        let lat_dms = DMS::new(60, 23, 34.76);
        let lon_dms = DMS::new(5, 19, 24.0);
        let coord = Coordinate::from_dms(lat_dms, lon_dms);
        assert!((coord.latitude - 60.39299).abs() < 0.00001);
        assert!((coord.longitude - 5.323333).abs() < 0.00001);
    }

    #[test]
    fn test_bounding_box_center() {
        let bbox = BoundingBox::new(59.0, 4.0, 61.0, 6.0);
        let center = bbox.center();
        assert_eq!(center.latitude, 60.0);
        assert_eq!(center.longitude, 5.0);
    }

    #[test]
    fn test_solar_time_calculation() {
        // Bergen, Norway: 5.323333° E
        // Expected offset: 5.323333 / 15 * 3600 = 1277.6 seconds ≈ 21.29 minutes
        let bergen = Coordinate::new(60.39299, 5.323333);
        let utc_time = Utc::now()
            .with_hour(12)
            .unwrap()
            .with_minute(0)
            .unwrap()
            .with_second(0)
            .unwrap()
            .with_nanosecond(0)
            .unwrap();

        let solar_time = calculate_solar_time(&bergen, utc_time);

        // Check offset is approximately 21.29 minutes (1277.6 seconds)
        assert!((solar_time.offset_seconds - 1277.6).abs() < 0.1);
        assert!((solar_time.offset_minutes() - 21.29).abs() < 0.01);

        // Solar time should be about 12:21:17
        assert_eq!(solar_time.time.hour(), 12);
        assert_eq!(solar_time.time.minute(), 21);
        assert!((solar_time.time.second() as f64 - 17.6).abs() < 1.0);
    }

    #[test]
    fn test_solar_time_greenwich() {
        // Greenwich: 0° longitude should have 0 offset
        let greenwich = Coordinate::new(51.4778, 0.0);
        let utc_time = Utc::now()
            .with_hour(12)
            .unwrap()
            .with_minute(0)
            .unwrap()
            .with_second(0)
            .unwrap()
            .with_nanosecond(0)
            .unwrap();

        let solar_time = calculate_solar_time(&greenwich, utc_time);
        assert_eq!(solar_time.offset_seconds, 0.0);
        assert_eq!(solar_time.time, utc_time);
    }

    #[test]
    fn test_solar_time_negative_longitude() {
        // New York: approximately -74° W
        // Expected offset: -74 / 15 * 3600 = -17,760 seconds = -296 minutes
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

        // Check offset is approximately -296 minutes
        assert!((solar_time.offset_minutes() + 296.024).abs() < 0.01);
    }
}
