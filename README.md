# Developer Toolbox

This simple desktop app is a collection of useful tools for developers and technical people.

- **Fully offline:** No need to worry about privacy or internet access; the app will never touch your network.
- **Native:** Desktop performance using Rust and Iced (no electron)
- **Customizable:** Apply your favorite theme and color scheme
- **Still growing:** I am constantly adding new tools as I discover new use cases

Tools include:

- [x] Text/buffer encoding conversion
  - [x] Base 64
  - [x] Base 64 (URL-safe)
  - [x] Hexadecimal
  - [x] Binary
  - [x] UTF-8
  - [x] UTF-16 BE
  - [x] UTF-16 LE
  - [x] UTF-32 BE
  - [x] UTF-32 LE
  - [x] UCS-2 BE
  - [x] UCS-2 LE
  - [x] Windows-1252 / Latin-1 (ASCII)
  - [x] CP347 / DOS Latin
- [x] Encode files as resource URLs
  - [x] Base64 resource URLs
  - [x] Percent-encoded URLs
- [x] Hash generator
  - Inputs
    - [x] Text
    - [x] Base64-encoded buffer
    - [x] Raw file
  - Algorithms
    - [x] CRC-32
    - [x] MD5
    - [x] SHA-1
    - [x] SHA-224
    - [x] SHA-256
    - [x] SHA-384
    - [x] SHA-512
    - [x] SHA3-256
    - [x] SHA3-512
    - [x] BLAKE3
- [x] Lorem ipsum text generator
- [x] Time tools
  - [x] Convert between ISO8601 timestamps, RFC 3339 timestamps, RFC 2822 timestamps, Unix timestamps, and human-readable date and time
  - [x] Parse or format any date+time in any format
  - [x] Get relative duration between now and any point in time
- [x] UUID tools
  - [x] Generate UUIDs of any version (v1-v8)
  - [x] Parse UUIDs of any version (v1-v8)
- [x] QR code/barcode tools
  - [x] Parse a QR code on the screen or upload an image
  - [x] Generate QR codes/bar codes in the following formats (with control over meta parameters like size and error correction)
    - [x] QR Code
    - [x] Aztec
    - [x] Code 128
    - [x] Code 39
    - [x] Code 93
    - [x] Codebar
    - [x] Data Matrix
    - [x] EAN-8
    - [x] EAN-13
    - [x] ITF
    - [x] PDF 417
    - [x] Telepen
    - [x] UPC-A
    - [x] UPC-E
- [x] URL query builder
  - [x] Parse URL query parameters -> JSON or a table view
  - [x] Edit JSON or table view -> convert to query parameters
- [x] JWT tools
  - [x] Parse JWTs
  - [x] Validate JWT signatures
  - [x] Generate and sign JWTs
- [ ] Color picker
  - [ ] Convert between RGB, HSL, HSV, CBYK, etc.
  - [ ] Visually build a color palette
- [ ] JSON/TOML/YAML
  - [ ] Beautify/minify/validate
  - [ ] Convert JSON <> TOML <> YAML
- [ ] Optimize/compress images
  - [ ] SVGs
- [ ] PGP sign/verify/encrypt/decrypt
- [x] Keycode viewer
- [ ] CRON
  - [ ] Parse
  - [ ] Generate
- [ ] Text diff

Screenshots:

![](images/screenshot_time.png)
![](images/screenshot_jwt.png)
![](images/screenshot_qr_code.png)
![](images/screenshot_data_url.png)
