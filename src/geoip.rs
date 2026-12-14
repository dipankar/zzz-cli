use std::net::IpAddr;
use std::path::Path;

use maxminddb::geoip2;

/// GeoIP lookup result
pub struct GeoResult {
    pub country_code: Option<String>,
    pub city: Option<String>,
}

/// GeoIP database reader wrapping MaxMind .mmdb files
pub struct GeoIpLookup {
    reader: maxminddb::Reader<Vec<u8>>,
}

impl GeoIpLookup {
    /// Open a MaxMind .mmdb database file
    pub fn open(path: &Path) -> Result<Self, maxminddb::MaxMindDBError> {
        let reader = maxminddb::Reader::open_readfile(path)?;
        Ok(Self { reader })
    }

    /// Look up an IP address and return country code + city
    pub fn lookup(&self, ip_str: &str) -> GeoResult {
        let ip: IpAddr = match ip_str.parse() {
            Ok(ip) => ip,
            Err(_) => {
                return GeoResult {
                    country_code: None,
                    city: None,
                };
            }
        };

        match self.reader.lookup::<geoip2::City>(ip) {
            Ok(record) => GeoResult {
                country_code: record
                    .country
                    .and_then(|c| c.iso_code)
                    .map(|s| s.to_string()),
                city: record
                    .city
                    .and_then(|c| c.names)
                    .and_then(|n| n.get("en").map(|s| s.to_string())),
            },
            Err(_) => GeoResult {
                country_code: None,
                city: None,
            },
        }
    }
}
