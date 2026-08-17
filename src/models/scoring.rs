use serde::{Deserialize, Serialize};

/// Weights for content performance scoring (must sum to 1.0)
#[derive(Debug, Clone)]
pub struct ScoringWeights {
    pub views: f64,
    pub unique_visitors: f64,
    pub time_on_page: f64,
    pub scroll_depth: f64,
    pub conversions: f64,
}

impl Default for ScoringWeights {
    fn default() -> Self {
        Self {
            views: 0.25,
            unique_visitors: 0.15,
            time_on_page: 0.25,
            scroll_depth: 0.15,
            conversions: 0.20,
        }
    }
}

/// Raw metrics for one page (input to scoring)
#[derive(Debug, Clone)]
pub struct PageMetrics {
    pub path: String,
    pub views: f64,
    pub unique_visitors: f64,
    pub avg_time_on_page_s: f64,
    pub max_scroll_depth_pct: f64,
    pub form_submissions: f64,
    /// Extra fields to pass through
    pub extra: serde_json::Value,
}

/// Scored page result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredPage {
    pub path: String,
    pub views: u64,
    pub unique_visitors: u64,
    pub avg_time_on_page_s: f64,
    pub max_scroll_depth_pct: f64,
    pub form_submissions: u64,
    pub content_score: f64,
    pub score_breakdown: ScoreBreakdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreBreakdown {
    pub views_component: f64,
    pub visitors_component: f64,
    pub time_component: f64,
    pub scroll_component: f64,
    pub conversion_component: f64,
}

/// Compute content scores for a set of pages using min-max normalization.
/// Each metric is normalized to 0-100, then weighted and summed.
pub fn score_pages(pages: &[PageMetrics], weights: &ScoringWeights) -> Vec<ScoredPage> {
    if pages.is_empty() {
        return Vec::new();
    }

    // Find min/max for each metric
    let (mut min_v, mut max_v) = (f64::MAX, f64::MIN);
    let (mut min_u, mut max_u) = (f64::MAX, f64::MIN);
    let (mut min_t, mut max_t) = (f64::MAX, f64::MIN);
    let (mut min_s, mut max_s) = (f64::MAX, f64::MIN);
    let (mut min_c, mut max_c) = (f64::MAX, f64::MIN);

    for p in pages {
        min_v = min_v.min(p.views);
        max_v = max_v.max(p.views);
        min_u = min_u.min(p.unique_visitors);
        max_u = max_u.max(p.unique_visitors);
        min_t = min_t.min(p.avg_time_on_page_s);
        max_t = max_t.max(p.avg_time_on_page_s);
        min_s = min_s.min(p.max_scroll_depth_pct);
        max_s = max_s.max(p.max_scroll_depth_pct);
        min_c = min_c.min(p.form_submissions);
        max_c = max_c.max(p.form_submissions);
    }

    pages
        .iter()
        .map(|p| {
            let norm_v = normalize(p.views, min_v, max_v);
            let norm_u = normalize(p.unique_visitors, min_u, max_u);
            let norm_t = normalize(p.avg_time_on_page_s, min_t, max_t);
            let norm_s = normalize(p.max_scroll_depth_pct, min_s, max_s);
            let norm_c = normalize(p.form_submissions, min_c, max_c);

            let score = weights.views * norm_v
                + weights.unique_visitors * norm_u
                + weights.time_on_page * norm_t
                + weights.scroll_depth * norm_s
                + weights.conversions * norm_c;

            ScoredPage {
                path: p.path.clone(),
                views: p.views as u64,
                unique_visitors: p.unique_visitors as u64,
                avg_time_on_page_s: round2(p.avg_time_on_page_s),
                max_scroll_depth_pct: round2(p.max_scroll_depth_pct),
                form_submissions: p.form_submissions as u64,
                content_score: round2(score),
                score_breakdown: ScoreBreakdown {
                    views_component: round2(weights.views * norm_v),
                    visitors_component: round2(weights.unique_visitors * norm_u),
                    time_component: round2(weights.time_on_page * norm_t),
                    scroll_component: round2(weights.scroll_depth * norm_s),
                    conversion_component: round2(weights.conversions * norm_c),
                },
            }
        })
        .collect()
}

fn normalize(value: f64, min: f64, max: f64) -> f64 {
    if (max - min).abs() < f64::EPSILON {
        50.0 // all values are equal
    } else {
        ((value - min) / (max - min)) * 100.0
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
