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
    pub fn open(path: &Path) -> Result<Self, maxminddb::MaxMindDbError> {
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

        let record = self
            .reader
            .lookup(ip)
            .ok()
            .and_then(|r| r.decode::<geoip2::City>().ok().flatten());
        match record {
            Some(record) => GeoResult {
                country_code: record.country.iso_code.map(|s| s.to_string()),
                city: record.city.names.english.map(|s| s.to_string()),
            },
            None => GeoResult {
                country_code: None,
                city: None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_database_is_an_error() {
        assert!(GeoIpLookup::open(Path::new("/nonexistent/GeoLite2-City.mmdb")).is_err());
    }

    /// Set ZZZ_TEST_MMDB to a GeoLite2-City.mmdb to exercise real lookups.
    #[test]
    fn lookup_with_real_database_if_available() {
        let Ok(path) = std::env::var("ZZZ_TEST_MMDB") else {
            return;
        };
        let geo = GeoIpLookup::open(Path::new(&path)).unwrap();
        let r = geo.lookup("8.8.8.8");
        assert_eq!(r.country_code.as_deref(), Some("US"));
        let none = geo.lookup("not-an-ip");
        assert!(none.country_code.is_none() && none.city.is_none());
    }
}
