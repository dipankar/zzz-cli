// GA4-level query engine module
// Re-exports the db::query_engine; will expand with funnel, cohort, segments

#[allow(unused_imports)]
mod builder;

// These re-exports will be used as the API stabilizes
#[allow(unused_imports)]
pub mod dimensions {
    pub use crate::models::query::Dimension;
}

#[allow(unused_imports)]
pub mod metrics {
    pub use crate::models::query::Metric;
}

#[allow(unused_imports)]
pub mod filters {
    pub use crate::models::query::{Filter, FilterOperator};
}
