# Lokaltid

Eit Rust-bibliotek for å rekna ut soltid (solar time) basert på geografiske koordinatar.

**✨ Ny funksjonalitet:** No med støtte for iOS og Android! [Sjå mobilintegrasjon →](MOBILE.md)

## Konsept

Soltid er eit tidssystem der klokka 12:00 alltid er når sola står i sør (på den lokale meridianen). Dette er forskjellig frå standardtidssoner som er faste regionar.

Utrekninga er basert på lengdegrad:
- Kvar 15° lengdegrad = 1 time forskjell
- Kvar 1° lengdegrad = 4 minutt forskjell
- Kvar 1' (boge-minutt) = 4 sekund forskjell
- Kvar 1" (boge-sekund) = ~0.067 sekund forskjell

Biblioteket støttar høg presisjon ned til boge-sekund-nivå.

## Funksjonalitet

- **🦀 Rust-bibliotek** - For direkte bruk i Rust-applikasjonar
- **📱 iOS & Android** - Automatisk genererte Swift og Kotlin bindings
- **💻 CLI-klient** - Kommandolinje-verktøy for testing
- **⚡ Rask** - Utrekningar tek < 1 mikrosekund
- **🎯 Presis** - Ned til boge-sekund-nivå
- **🌍 Plattformuavhengig** - Fungerer på alle plattformer

## Installasjon

Legg til i `Cargo.toml`:

```toml
[dependencies]
lokaltid = "0.1.0"
```

## Bruk som bibliotek

```rust
use lokaltid::{Coordinate, calculate_solar_time};
use chrono::Utc;

fn main() {
    // Bergen, Norge
    let bergen = Coordinate::new(60.39299, 5.323333);
    
    // Rekn ut soltid for no
    let solar_time = calculate_solar_time(&bergen, Utc::now());
    
    println!("Soltid: {}", solar_time);
    println!("Offset frå UTC: {} minutt", solar_time.offset_minutes());
}
```

### Eksempel med DMS-format (Degrees, Minutes, Seconds)

```rust
use lokaltid::{Coordinate, DMS, calculate_solar_time};
use chrono::Utc;

fn main() {
    // Bergen: 60°23'34.76"N, 5°19'24"E
    let lat_dms = DMS::new(60, 23, 34.76);
    let lon_dms = DMS::new(5, 19, 24.0);
    let bergen = Coordinate::from_dms(lat_dms, lon_dms);
    
    let solar_time = calculate_solar_time(&bergen, Utc::now());
    println!("Soltid: {}", solar_time);
}
```

### Eksempel med omtrentleg posisjon (bounding box)

```rust
use lokaltid::{BoundingBox, calculate_solar_time};
use chrono::Utc;

fn main() {
    // Omtrentleg posisjon for Vestlandet
    let bbox = BoundingBox::new(59.0, 4.0, 61.0, 6.0);
    let center = bbox.center();
    
    let solar_time = calculate_solar_time(&center, Utc::now());
    println!("Soltid (senterpunkt): {}", solar_time);
}
```

## Mobilapplikasjonar (iOS & Android)

Biblioteket kan enkelt brukast i iOS og Android-appar via automatisk genererte bindings. Appen hentar GPS-koordinatar frå operativsystemet og sender dei til Rust-biblioteket for utrekning.

**📱 [Les fullstendig mobilintegrasjonsguide →](MOBILE.md)**

Kort oversikt:
- **iOS (Swift)**: Bruk CoreLocation for GPS, kall Rust via Swift bindings
- **Android (Kotlin)**: Bruk FusedLocationProvider for GPS, kall Rust via Kotlin bindings
- **Automatiske bindings**: Generert via Mozilla sin UniFFI
- **Rask**: Utrekningar tar < 1 mikrosekund

## CLI-klient

Biblioteket inkluderer ein kommandolinje-klient for å testa utrekningar.

### Installasjon

```bash
cargo install --path .
```

### Bruk

#### Desimalgradar

```bash
# Bergen, Norge
lokaltid decimal --lat 60.39299 --lon 5.323333

# Med verbose output
lokaltid decimal --lat 60.39299 --lon 5.323333 --verbose

# Med spesifikk UTC-tid
lokaltid decimal --lat 60.39299 --lon 5.323333 --utc "2026-01-01T15:30:00Z"
```

#### DMS-format (Degrees, Minutes, Seconds)

```bash
# Bergen: 60°23'34.76"N, 5°19'24"E
lokaltid dms --lat-deg 60 --lat-min 23 --lat-sec 34.76 \
             --lon-deg 5 --lon-min 19 --lon-sec 24.0
```

#### Bounding box (omtrentleg posisjon)

```bash
# Reknar soltid for senterpunktet
lokaltid bbox --min-lat 59.0 --min-lon 4.0 \
              --max-lat 61.0 --max-lon 6.0
```

#### GPS (kun macOS)

```bash
# Bruker GPS til å henta noverande posisjon
lokaltid gps

# Med verbose output
lokaltid gps --verbose
```

**Merk:** GPS-funksjonaliteten krev at Location Services er aktivert på macOS, og at programmet har løyve til å bruka posisjon.

### Eksempel på output

```
Position:     60°23'34.760"N, 5°19'24.000"E
UTC:          15:30:00
Offset:       +00:21:17.600
Solar time:   15:51:17.600
```

Med `--verbose`:

```
═══════════════════════════════════════════════════
Position:       60°23'34.760"N, 5°19'24.000"E
Decimal coords: 60.392989°, 5.323333°
───────────────────────────────────────────────────
UTC time:       2026-01-01 15:30:00.000
Solar offset:   +00:21:17.600
                (21.293333 minutes)
Solar time:     2026-01-01 15:51:17.600
═══════════════════════════════════════════════════
```

## Testing

```bash
# Køyr alle testar
cargo test

# Køyr testar med output
cargo test -- --nocapture

# Køyr berre integrasjonstestane
cargo test --test integration_test
```

## API-dokumentasjon

```bash
cargo doc --open
```

## Presisjon

Biblioteket bruker 64-bit floating point (`f64`) for alle utrekningar, noko som gjev presisjon på ~15-17 signifikante siffer. Dette er meir enn nok for boge-sekund-presisjon:

- 1" (boge-sekund) = 1/3600° ≈ 0.000278°
- Tidsdifferanse per boge-sekund: ~0.067 sekund (1/15 sekund)

## Lisensiering

Vennligst spesifiser lisens før publisering.

## Bidrag

Bidrag er velkomne! Opne ein issue eller pull request på GitHub.

## Eksempel på bruk i andre program

```rust
// I eit anna Rust-program
use lokaltid::{Coordinate, calculate_solar_time};
use chrono::Utc;

// Få posisjonen frå ein sensor eller brukarinput
let position = get_user_position(); // Din eigen funksjon
let coord = Coordinate::new(position.lat, position.lon);

// Rekn ut soltid
let solar_time = calculate_solar_time(&coord, Utc::now());

// Bruk soltida i programmet ditt
display_solar_clock(solar_time.time);
```

## Framtidige funksjonar

- [ ] Støtte for "equation of time" for meir presis soltid
- [ ] Konvertering mellom soltid og standard tidssoner
- [ ] Støtte for fleire GPS-kjelder (Linux, Windows)
- [ ] Optimalisering for batch-utrekningar
