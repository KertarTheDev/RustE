//! Read-only prompt-cache re-billing estimates, ported from Pi cache-stats.ts.
//! These compare recorded requests; they are not provider invoices. Callers
//! supply complete prompt categories and any explicitly known read price.
use crate::{Result, fail};
use serde::Serialize;

pub const CACHE_TTL_MS: u64 = 5 * 60 * 1000;
pub const NOISE_FLOOR_TOKENS: u64 = 1024;

#[derive(Debug, Clone, Copy, Default)]
pub struct Costs {
    pub input: Option<f64>,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
}
pub struct Request<'a> {
    pub provider: &'a str,
    pub model: &'a str,
    /// Uncached input, unlike OpenAI's inclusive prompt_tokens.
    pub input: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub timestamp_ms: Option<f64>,
    pub costs: Costs,
    /// Explicit caller-supplied dollars per million cached tokens, used only
    /// when this request has no cache reads. None keeps that price unknown.
    pub cache_read_price: Option<f64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct CacheMiss {
    pub missed_tokens: u64,
    pub missed_cost: Option<f64>,
    pub idle_ms: Option<f64>,
    pub model_changed: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Totals {
    pub missed_tokens: u64,
    pub miss_count: u64,
    pub missed_cost: Option<f64>,
    pub known_missed_cost: f64,
    pub missing_cost_misses: u64,
    /// Incomplete prompt categories break the comparison chain.
    pub incomplete_records: u64,
}
impl Default for Totals {
    fn default() -> Self {
        Self {
            missed_tokens: 0,
            miss_count: 0,
            missed_cost: Some(0.0),
            known_missed_cost: 0.0,
            missing_cost_misses: 0,
            incomplete_records: 0,
        }
    }
}
struct Previous {
    prompt: u64,
    provider: String,
    model: String,
    timestamp_ms: Option<f64>,
    reported_cache: bool,
}
#[derive(Default)]
pub struct Scan {
    previous: Option<Previous>,
    totals: Totals,
}
fn sum(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b)
        .ok_or_else(|| std::io::Error::other("Cache statistics exceed counter range").into())
}
fn valid_cost(value: Option<f64>) -> Result<()> {
    if value.is_some_and(|v| !v.is_finite() || v < 0.0) {
        return fail("Invalid cache usage cost");
    }
    Ok(())
}
impl Scan {
    pub fn totals(&self) -> &Totals {
        &self.totals
    }
    /// Compaction and branch summaries legitimately replace the prompt.
    pub fn reset(&mut self) {
        self.previous = None;
    }
    /// A partial report cannot establish what was in the preceding prompt.
    pub fn incomplete(&mut self) -> Result<()> {
        let count = sum(self.totals.incomplete_records, 1)?;
        self.previous = None;
        self.totals.incomplete_records = count;
        Ok(())
    }
    /// Returns this request's miss and updates totals atomically. Zero-prompt
    /// reports preserve the previous request, as in Pi. Model changes count;
    /// the noise floor and sticky prior cache activity follow the pinned scan.
    pub fn observe(&mut self, request: Request<'_>) -> Result<Option<CacheMiss>> {
        for cost in [
            request.costs.input,
            request.costs.cache_read,
            request.costs.cache_write,
            request.cache_read_price,
        ] {
            valid_cost(cost)?;
        }
        if request.timestamp_ms.is_some_and(|v| !v.is_finite()) {
            return fail("Invalid cache request timestamp");
        }
        let written = sum(request.input, request.cache_write)?;
        let prompt = sum(written, request.cache_read)?;
        let cache = sum(request.cache_read, request.cache_write)?;
        let miss = if let Some(previous) = &self.previous {
            let missed = previous
                .prompt
                .min(prompt)
                .saturating_sub(request.cache_read);
            if prompt > 0 && (cache > 0 || previous.reported_cache) && missed > NOISE_FLOOR_TOKENS {
                let paid = if written == 0 {
                    Some(0.0)
                } else {
                    request
                        .costs
                        .input
                        .zip(request.costs.cache_write)
                        .map(|(input, write)| (input + write) / written as f64)
                };
                let read = if request.cache_read > 0 {
                    request
                        .costs
                        .cache_read
                        .map(|v| v / request.cache_read as f64)
                } else {
                    request.cache_read_price.map(|v| v / 1_000_000.0)
                };
                let missed_cost = if paid == Some(0.0) {
                    Some(0.0)
                } else {
                    paid.zip(read)
                        .map(|(paid, read)| missed as f64 * (paid - read).max(0.0))
                };
                valid_cost(paid)?;
                valid_cost(read)?;
                valid_cost(missed_cost)?;
                let idle_ms = request
                    .timestamp_ms
                    .zip(previous.timestamp_ms)
                    .map(|(now, before)| (now - before).max(0.0));
                valid_cost(idle_ms)?;
                Some(CacheMiss {
                    missed_tokens: missed,
                    missed_cost,
                    idle_ms,
                    model_changed: request.provider != previous.provider
                        || request.model != previous.model,
                })
            } else {
                None
            }
        } else {
            None
        };
        let mut totals = self.totals.clone();
        if let Some(miss) = miss {
            totals.missed_tokens = sum(totals.missed_tokens, miss.missed_tokens)?;
            totals.miss_count = sum(totals.miss_count, 1)?;
            if let Some(cost) = miss.missed_cost {
                totals.known_missed_cost += cost;
                valid_cost(Some(totals.known_missed_cost))?;
                totals.missed_cost = totals.missed_cost.map(|total| total + cost);
                valid_cost(totals.missed_cost)?;
            } else {
                totals.missing_cost_misses = sum(totals.missing_cost_misses, 1)?;
                totals.missed_cost = None;
            }
        }
        if prompt > 0 {
            self.previous = Some(Previous {
                prompt,
                provider: request.provider.to_owned(),
                model: request.model.to_owned(),
                timestamp_ms: request.timestamp_ms,
                reported_cache: cache > 0
                    || self.previous.as_ref().is_some_and(|v| v.reported_cache),
            });
        }
        self.totals = totals;
        Ok(miss)
    }
}
