# NMEA parsing library for use on ESP32-C6

## Use

- firmware should only need this shape:

```Rust
let mut parser = NmeaParser::new();

    for &byte in uart_bytes {
        if let Some(result) = parser.feed(byte) {
            match result { ... }
        }
    }
```
