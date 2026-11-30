//! Explicit offline rate calculations, ported from pinned Pi calculateCost.
//! Saved configured estimates are not provider invoices.
use crate::{Result, chat::Usage, fail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type PriceBook = BTreeMap<String, ModelCost>;
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rates {
    pub input: f64,
    pub output: f64,
    pub cache_read: f64,
    pub cache_write: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tier {
    pub input_tokens_above: u64,
    pub rates: Rates,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelCost {
    pub rates: Rates,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tiers: Vec<Tier>,
}
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Counts {
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cache_write: u64,
    pub cache_write_1h: u64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Costs {
    pub input: Option<f64>,
    pub output: Option<f64>,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
    /// Uncached input plus writes, when their combined price is known.
    pub paid: Option<f64>,
    pub total: Option<f64>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    ConfiguredRates,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub version: u32,
    pub basis: Basis,
    pub model: String,
    /// The complete bounded schedule preserves tier selection after config changes.
    pub schedule: ModelCost,
    pub estimated: Costs,
}
impl Rates {
    pub fn validate(&self) -> Result<()> {
        // Keeps calculations finite for every representable u64 counter.
        if [self.input, self.output, self.cache_read, self.cache_write]
            .iter()
            .any(|v| !v.is_finite() || *v < 0.0 || *v > 1e12)
        {
            return fail("Invalid configured token rates");
        }
        Ok(())
    }
}
fn model_name(name: &str) -> bool {
    !name.trim().is_empty() && name.len() <= 512 && !name.chars().any(char::is_control)
}
pub fn validate_book(book: &PriceBook) -> Result<()> {
    if book.len() > 128 {
        return fail("Too many configured model prices");
    }
    for (name, cost) in book {
        if !model_name(name) {
            return fail("Invalid priced model identity");
        }
        cost.validate()?;
    }
    Ok(())
}
impl ModelCost {
    pub fn validate(&self) -> Result<()> {
        self.rates.validate()?;
        if self.tiers.len() > 32 {
            return fail("Too many configured price tiers");
        }
        let mut seen = BTreeSet::new();
        for tier in &self.tiers {
            tier.rates.validate()?;
            if !seen.insert(tier.input_tokens_above) {
                return fail("Duplicate price tier threshold");
            }
        }
        Ok(())
    }
    pub fn selected(&self, prompt: u64) -> Rates {
        self.tiers
            .iter()
            .filter(|tier| prompt > tier.input_tokens_above)
            .max_by_key(|tier| tier.input_tokens_above)
            .map_or(self.rates, |tier| tier.rates)
    }
    /// Fully specified Pi categories, including the optional one-hour write subset.
    pub fn calculate(&self, counts: Counts) -> Result<Costs> {
        self.validate()?;
        let prompt = counts
            .input
            .checked_add(counts.cache_read)
            .and_then(|v| v.checked_add(counts.cache_write))
            .ok_or("Pricing prompt exceeds counter range")?;
        if counts.cache_write_1h > counts.cache_write {
            return fail("Invalid one-hour cache write subset");
        }
        let rates = self.selected(prompt);
        let input = rates.input / 1_000_000.0 * counts.input as f64;
        let output = rates.output / 1_000_000.0 * counts.output as f64;
        let read = rates.cache_read / 1_000_000.0 * counts.cache_read as f64;
        let write = (rates.cache_write * (counts.cache_write - counts.cache_write_1h) as f64
            + rates.input * 2.0 * counts.cache_write_1h as f64)
            / 1_000_000.0;
        Ok(Costs {
            input: Some(input),
            output: Some(output),
            cache_read: Some(read),
            cache_write: Some(write),
            paid: Some(input + write),
            total: Some(input + output + read + write),
        })
    }
    fn native(&self, usage: &Usage) -> Result<Costs> {
        self.validate()?;
        usage.validate_counters()?;
        if usage.reported != Some(true) {
            return fail("Pricing requires reported input and output");
        }
        let rates = self.selected(usage.input);
        let read_known = usage.input == 0
            || usage
                .details
                .as_ref()
                .is_some_and(|v| v.cache_read_reported);
        let write_known = usage.input == 0
            || usage
                .details
                .as_ref()
                .is_some_and(|v| v.cache_write_reported);
        let written = usage.details.as_ref().map_or(0, |v| v.cache_write);
        if usage
            .cached
            .checked_add(written)
            .is_none_or(|v| v > usage.input)
        {
            return fail("Pricing cache categories exceed inclusive input");
        }
        if read_known && write_known {
            return self.calculate(Counts {
                input: usage.input - usage.cached - written,
                output: usage.output,
                cache_read: usage.cached,
                cache_write: written,
                cache_write_1h: 0,
            });
        }
        let input = if usage.input == 0 || rates.input == 0.0 {
            Some(0.0)
        } else if read_known && write_known {
            Some(rates.input / 1_000_000.0 * (usage.input - usage.cached - written) as f64)
        } else {
            None
        };
        let read = if usage.input == 0 || rates.cache_read == 0.0 {
            Some(0.0)
        } else if read_known {
            Some(rates.cache_read / 1_000_000.0 * usage.cached as f64)
        } else {
            None
        };
        let write = if usage.input == 0 || rates.cache_write == 0.0 {
            Some(0.0)
        } else if write_known {
            Some(rates.cache_write * written as f64 / 1_000_000.0)
        } else {
            None
        };
        let output = rates.output / 1_000_000.0 * usage.output as f64;
        let paid = input.zip(write).map(|(i, w)| i + w).or_else(|| {
            if read_known && rates.input == rates.cache_write {
                Some(rates.input / 1_000_000.0 * (usage.input - usage.cached) as f64)
            } else {
                None
            }
        });
        let prompt = paid.zip(read).map(|(p, r)| p + r).or_else(|| {
            if !read_known
                && !write_known
                && rates.input == rates.cache_read
                && rates.input == rates.cache_write
            {
                Some(rates.input / 1_000_000.0 * usage.input as f64)
            } else if !read_known && write_known && rates.input == rates.cache_read {
                Some(
                    rates.input / 1_000_000.0 * (usage.input - written) as f64
                        + write.unwrap_or(0.0),
                )
            } else {
                None
            }
        });
        Ok(Costs {
            input,
            output: Some(output),
            cache_read: read,
            cache_write: write,
            paid,
            total: prompt.map(|v| v + output),
        })
    }
}
impl Snapshot {
    pub fn for_usage(model: &str, schedule: &ModelCost, usage: &Usage) -> Result<Self> {
        if !model_name(model) {
            return fail("Invalid priced response identity");
        }
        Ok(Self {
            version: 1,
            basis: Basis::ConfiguredRates,
            model: model.into(),
            schedule: schedule.clone(),
            estimated: schedule.native(usage)?,
        })
    }
    pub fn validate_for(&self, usage: &Usage) -> Result<()> {
        if self.version != 1
            || !model_name(&self.model)
            || self.estimated != self.schedule.native(usage)?
        {
            return fail("Configured price snapshot differs from its recorded usage");
        }
        Ok(())
    }
}
/// Resolve the actual response model exactly. An unconfigured alias stays unknown.
pub fn annotate(
    book: &PriceBook,
    requested: &str,
    response: Option<&str>,
    usage: &mut Usage,
) -> Result<()> {
    usage.validate_counters()?;
    usage.cost = None;
    if usage.reported == Some(true) {
        let model = response.unwrap_or(requested);
        if let Some(schedule) = book.get(model) {
            usage.cost = Some(Box::new(Snapshot::for_usage(model, schedule, usage)?));
        }
    }
    Ok(())
}
