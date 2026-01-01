# Mobile Integration (iOS & Android)

Lokaltid can be used in mobile apps on iOS and Android via automatically generated bindings.

## Architecture

The Rust library provides:
- **Core calculation logic** - Platform-independent solar time calculations
- **Mobile FFI layer** - Simple functions that mobile apps can call
- **Automatic bindings** - Generated Swift (iOS) and Kotlin (Android) code via UniFFI

Your mobile app:
1. Gets GPS coordinates from the OS (CoreLocation on iOS, FusedLocationProvider on Android)
2. Passes coordinates to the Rust library
3. Receives solar time calculation results

## Building for Mobile

### iOS (Swift)

1. Build the library for iOS targets:
```bash
# Install cargo-lipo for building iOS universal libraries
cargo install cargo-lipo

# Add iOS targets
rustup target add aarch64-apple-ios x86_64-apple-ios aarch64-apple-ios-sim

# Build for iOS
cargo lipo --release
```

2. Generate Swift bindings:
```bash
cargo run --bin uniffi-bindgen generate src/lokaltid.udl --language swift --out-dir target/ios
```

3. In your Xcode project:
   - Add the generated `.swift` file
   - Link the `.a` library from `target/universal/release/`
   - Configure library search paths

4. Use in Swift:
```swift
import CoreLocation
import lokaltid

class SolarTimeManager {
    let locationManager = CLLocationManager()
    
    func calculateSolarTime() {
        guard let location = locationManager.location else { return }
        
        let timestamp = Int64(Date().timeIntervalSince1970)
        
        do {
            let solarTime = try calculateSolarTimeForLocation(
                latitude: location.coordinate.latitude,
                longitude: location.coordinate.longitude,
                unixTimestamp: timestamp
            )
            
            print("Solar time: \(solarTime.timeString)")
            print("Offset: \(solarTime.offsetFormatted)")
        } catch {
            print("Error: \(error)")
        }
    }
    
    // Or use the convenience function with current time
    func calculateSolarTimeNow() {
        guard let location = locationManager.location else { return }
        
        do {
            let solarTime = try calculateSolarTimeNow(
                latitude: location.coordinate.latitude,
                longitude: location.coordinate.longitude
            )
            
            print("Solar time now: \(solarTime.timeString)")
        } catch {
            print("Error: \(error)")
        }
    }
}
```

### Android (Kotlin)

1. Build the library for Android targets:
```bash
# Add Android targets
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android

# Install cargo-ndk for building Android libraries
cargo install cargo-ndk

# Build for Android
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86 -t x86_64 -o ./jniLibs build --release
```

2. Generate Kotlin bindings:
```bash
cargo run --bin uniffi-bindgen generate src/lokaltid.udl --language kotlin --out-dir target/android
```

3. In your Android Studio project:
   - Copy generated `.kt` file to your Kotlin source directory
   - Copy `.so` files to `src/main/jniLibs/`
   - Add to your `build.gradle`:
```gradle
android {
    sourceSets {
        main {
            jniLibs.srcDirs = ['src/main/jniLibs']
        }
    }
}
```

4. Use in Kotlin:
```kotlin
import android.location.Location
import com.google.android.gms.location.FusedLocationProviderClient
import lokaltid.*

class SolarTimeManager(private val fusedLocationClient: FusedLocationProviderClient) {
    
    suspend fun calculateSolarTime(): SolarTime? {
        val location = fusedLocationClient.lastLocation.await() ?: return null
        val timestamp = System.currentTimeMillis() / 1000
        
        return try {
            calculateSolarTimeForLocation(
                latitude = location.latitude,
                longitude = location.longitude,
                unixTimestamp = timestamp
            )
        } catch (e: LokaltidException.InvalidCoordinate) {
            null
        }
    }
    
    // Or use the convenience function
    suspend fun calculateSolarTimeNow(): SolarTime? {
        val location = fusedLocationClient.lastLocation.await() ?: return null
        
        return try {
            calculateSolarTimeNow(
                latitude = location.latitude,
                longitude = location.longitude
            )
        } catch (e: LokaltidException.InvalidCoordinate) {
            null
        }
    }
    
    fun displaySolarTime(solarTime: SolarTime) {
        println("Solar time: ${solarTime.timeString}")
        println("Offset: ${solarTime.offsetFormatted}")
        println("Offset in minutes: ${solarTime.offsetMinutes}")
    }
}
```

## API Reference

### Functions

#### `calculateSolarTimeForLocation(latitude: Double, longitude: Double, unixTimestamp: Int64) -> SolarTime`

Calculate solar time for a specific location and time.

**Parameters:**
- `latitude`: Latitude in decimal degrees (-90 to +90)
- `longitude`: Longitude in decimal degrees (-180 to +180)
- `unixTimestamp`: Unix timestamp in seconds

**Returns:** `SolarTime` object with calculation results

**Throws:** `InvalidCoordinate` if coordinates are out of range

#### `calculateSolarTimeNow(latitude: Double, longitude: Double) -> SolarTime`

Calculate solar time for a specific location using current time.

**Parameters:**
- `latitude`: Latitude in decimal degrees (-90 to +90)
- `longitude`: Longitude in decimal degrees (-180 to +180)

**Returns:** `SolarTime` object with calculation results

**Throws:** `InvalidCoordinate` if coordinates are out of range

### Data Types

#### `SolarTime`

Result object containing solar time calculation:

- `timeString: String` - ISO 8601 formatted solar time
- `offsetSeconds: Double` - Offset from UTC in seconds
- `offsetMinutes: Double` - Offset from UTC in minutes
- `offsetHours: Double` - Offset from UTC in hours
- `offsetFormatted: String` - Formatted offset (+/-HH:MM:SS.SSS)
- `unixTimestamp: Int64` - Unix timestamp of solar time

#### `LokaltidError`

Error types:
- `InvalidCoordinate` - Coordinates are outside valid range

## Example Projects

See the `examples/` directory for complete example projects:
- `examples/ios/` - SwiftUI app example
- `examples/android/` - Jetpack Compose app example

## Performance

The calculations are performed in native Rust code, making them extremely fast:
- Typical calculation time: < 1 microsecond
- No blocking or network calls
- Thread-safe and can be called from any thread

## Requirements

### iOS
- iOS 13.0+
- Xcode 12.0+
- Swift 5.0+

### Android
- Android API 21+ (Android 5.0)
- Kotlin 1.6+
- Android Studio Arctic Fox or later

## Troubleshooting

### iOS: "Library not found"
Make sure the library search paths in Xcode include the directory with `liblokaltid.a`.

### Android: "UnsatisfiedLinkError"
Ensure the `.so` files are correctly placed in `jniLibs/` with the correct architecture subdirectories.

### Build errors with uniffi
Make sure you have the latest version of `uniffi-bindgen`:
```bash
cargo install uniffi-bindgen-cli
```

## License

Same as the main library.
