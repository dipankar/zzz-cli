use std::collections::HashSet;
use std::sync::Arc;

use tokio::sync::RwLock;

use crate::config::CollectorConfig;
use crate::db::connection::AnalyticsDb;
use crate::geoip::GeoIpLookup;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub analytics_db: Arc<AnalyticsDb>,
    pub config: Arc<CollectorConfig>,
    pub api_keys: Arc<RwLock<HashSet<String>>>,
    pub geoip: Option<Arc<GeoIpLookup>>,
}

impl AppState {
    pub fn new(
        analytics_db: AnalyticsDb,
        config: CollectorConfig,
        geoip: Option<GeoIpLookup>,
    ) -> Self {
        let api_keys: HashSet<String> = config.auth.keys.iter().cloned().collect();
        Self {
            analytics_db: Arc::new(analytics_db),
            config: Arc::new(config),
            api_keys: Arc::new(RwLock::new(api_keys)),
            geoip: geoip.map(Arc::new),
        }
    }
}
