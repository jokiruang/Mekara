use std::future::Future;

use serde::{Deserialize, Serialize};

use crate::modules::analytics::domain::{Period, ratio};
use crate::shared::AppError;

#[derive(Debug, Default, Serialize)]
pub struct Trend<T> {
    pub labels: Vec<String>,
    pub values: Vec<T>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TrendPoint {
    pub label: String,
    pub revenue_idr: i64,
    pub registered: i64,
    pub paying: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LabeledValue {
    pub label: String,
    pub value: i64,
}

#[derive(Debug, Deserialize)]
pub struct Totals {
    pub students: i64,
    pub active_products: i64,
    pub pending_claims: i64,
    pub gross_idr: i64,
    pub refund_idr: i64,
    pub fee_idr: i64,
    pub paying_users: i64,
}

#[derive(Debug, Deserialize)]
pub struct Sales {
    pub revenue_by_product: Vec<LabeledValue>,
    pub sales_by_product: Vec<LabeledValue>,
    pub sales_by_kind: Vec<LabeledValue>,
}

#[derive(Debug, Deserialize)]
pub struct SourceCount {
    pub source: String,
    pub registered: i64,
    pub paying: i64,
    pub claimed: i64,
    pub revenue_idr: i64,
}

#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub students: i64,
    pub revenue_idr: i64,
    pub active_products: i64,
    pub pending_claims: i64,
    pub revenue_trend: Trend<i64>,
    pub registration_trend: Trend<i64>,
}

#[derive(Debug, Serialize)]
pub struct Business {
    pub gross_idr: i64,
    pub refund_idr: i64,
    pub after_refund_idr: i64,
    pub fee_idr: i64,
    pub net_idr: i64,
    pub paying_users: i64,
    pub trend: Trend<i64>,
    pub revenue_by_product: Vec<LabeledValue>,
    pub sales_by_product: Vec<LabeledValue>,
    pub sales_by_kind: Vec<LabeledValue>,
}

#[derive(Debug, Serialize)]
pub struct MarketingTrend {
    pub labels: Vec<String>,
    pub registered: Vec<i64>,
    pub paying: Vec<i64>,
}

#[derive(Debug, Serialize)]
pub struct SourceRow {
    pub source: String,
    pub registered: i64,
    pub paid_conversion: Option<f64>,
    pub claim_conversion: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Marketing {
    pub students: i64,
    pub paid_conversion: Option<f64>,
    pub claim_conversion: Option<f64>,
    pub trend: MarketingTrend,
    pub acquisition: Vec<LabeledValue>,
    pub revenue_by_source: Vec<LabeledValue>,
    pub sources: Vec<SourceRow>,
}

pub trait AnalyticsRepository: Send + Sync {
    fn totals(&self, period: Period) -> impl Future<Output = Result<Totals, AppError>> + Send;
    fn trend(&self, period: Period) -> impl Future<Output = Result<Vec<TrendPoint>, AppError>> + Send;
    fn sales(&self, period: Period) -> impl Future<Output = Result<Sales, AppError>> + Send;
    fn sources(&self, period: Period) -> impl Future<Output = Result<Vec<SourceCount>, AppError>> + Send;
}

pub struct AnalyticsService<'a, R> {
    repo: &'a R,
}

fn series(points: &[TrendPoint], value: impl Fn(&TrendPoint) -> i64) -> Trend<i64> {
    Trend {
        labels: points.iter().map(|p| p.label.clone()).collect(),
        values: points.iter().map(value).collect(),
    }
}

impl<'a, R: AnalyticsRepository> AnalyticsService<'a, R> {
    pub fn new(repo: &'a R) -> Self {
        Self { repo }
    }

    pub async fn dashboard(&self) -> Result<Dashboard, AppError> {
        let totals = self.repo.totals(Period::AllTime).await?;
        let points = self.repo.trend(Period::Days30).await?;
        Ok(Dashboard {
            students: totals.students,
            revenue_idr: totals.gross_idr - totals.refund_idr,
            active_products: totals.active_products,
            pending_claims: totals.pending_claims,
            revenue_trend: series(&points, |p| p.revenue_idr),
            registration_trend: series(&points, |p| p.registered),
        })
    }

    pub async fn business(&self, period: Period) -> Result<Business, AppError> {
        let totals = self.repo.totals(period).await?;
        let points = self.repo.trend(period).await?;
        let sales = self.repo.sales(period).await?;
        let after_refund_idr = totals.gross_idr - totals.refund_idr;
        Ok(Business {
            gross_idr: totals.gross_idr,
            refund_idr: totals.refund_idr,
            after_refund_idr,
            fee_idr: totals.fee_idr,
            net_idr: after_refund_idr - totals.fee_idr,
            paying_users: totals.paying_users,
            trend: series(&points, |p| p.revenue_idr),
            revenue_by_product: sales.revenue_by_product,
            sales_by_product: sales.sales_by_product,
            sales_by_kind: sales.sales_by_kind,
        })
    }

    /// Konversi memakai siswa yang mendaftar pada periode itu, baik sebagai pembilang maupun pembagi.
    pub async fn marketing(&self, period: Period) -> Result<Marketing, AppError> {
        let points = self.repo.trend(period).await?;
        let sources = self.repo.sources(period).await?;
        let sum = |value: fn(&SourceCount) -> i64| sources.iter().map(value).sum::<i64>();
        let (students, paying, claimed) = (sum(|s| s.registered), sum(|s| s.paying), sum(|s| s.claimed));
        let labeled = |value: fn(&SourceCount) -> i64| {
            sources
                .iter()
                .map(|s| LabeledValue {
                    label: s.source.clone(),
                    value: value(s),
                })
                .collect()
        };
        Ok(Marketing {
            students,
            paid_conversion: ratio(paying, students),
            claim_conversion: ratio(claimed, students),
            trend: MarketingTrend {
                labels: points.iter().map(|p| p.label.clone()).collect(),
                registered: points.iter().map(|p| p.registered).collect(),
                paying: points.iter().map(|p| p.paying).collect(),
            },
            acquisition: labeled(|s| s.registered),
            revenue_by_source: labeled(|s| s.revenue_idr),
            sources: sources
                .iter()
                .map(|s| SourceRow {
                    source: s.source.clone(),
                    registered: s.registered,
                    paid_conversion: ratio(s.paying, s.registered),
                    claim_conversion: ratio(s.claimed, s.registered),
                })
                .collect(),
        })
    }
}
