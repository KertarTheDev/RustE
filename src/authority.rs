//! Trusted registration, effective permissions and request validation.
use crate::{Result, fail, schema::Schema, sha};
use local_agent_core::{chat::ToolCall, harness::Executor};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The application's declared filesystem scope for a tool.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    Project,
    Global,
}

/// Describes authority for the approval display and any independent review.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Permission {
    pub scope: Scope,
    pub writes: bool,
    pub direct_network: bool,
    pub purpose: String,
    pub resources: Vec<String>,
    pub expected_destinations: Vec<String>,
}

/// A tool exposed by the trusted host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub schema: Value,
    pub permission: Permission,
}

#[derive(Default)]
pub struct Registry {
    entries: BTreeMap<String, (ToolSpec, Schema)>,
}
pub(crate) fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

impl Registry {
    /// Register one tool. The accepted JSON Schema subset is bounded and offline.
    pub fn register(&mut self, tool: ToolSpec) -> Result<()> {
        if self.entries.len() >= local_agent_core::chat::MAX_TOOLS
            || !identifier(&tool.name)
            || self.entries.contains_key(&tool.name)
            || tool.description.trim().is_empty()
            || tool.description.len() > 4096
            || tool.permission.purpose.trim().is_empty()
            || serde_json::to_vec(&tool)?.len() > 64 * 1024
        {
            return fail("Invalid, duplicate or oversized tool definition");
        }
        let schema = Schema::arguments(&tool.schema)?;
        self.entries.insert(tool.name.clone(), (tool, schema));
        Ok(())
    }

    pub fn tool(&self, name: &str) -> Option<&ToolSpec> {
        self.entries.get(name).map(|(tool, _)| tool)
    }

    pub fn tools(&self) -> impl Iterator<Item = &ToolSpec> {
        self.entries.values().map(|(choice, _)| choice)
    }

    pub fn definitions(&self) -> Vec<Value> {
        self.tools().map(|tool| json!({
            "type":"function",
            "function":{"name":tool.name,"description":tool.description,"parameters":tool.schema}
        })).collect()
    }

    pub fn validate_call(&self, call: &ToolCall) -> Result<(&ToolSpec, Value)> {
        let (tool, schema) = self
            .entries
            .get(&call.name)
            .ok_or("Tool is outside the approved registry")?;
        let args = call.params()?;
        schema.check(&args)?;
        Ok((tool, args))
    }
}

/// Immutable permission display and approval input. The host supplies the full
/// effective configuration, including resource identities but excluding secrets.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Manifest {
    host: String,
    project: Value,
    settings: Value,
    tools: Vec<ToolSpec>,
    version: u32,
}

impl Manifest {
    pub fn new(host: &str, project: Value, settings: Value, registry: &Registry) -> Result<Self> {
        if !identifier(host) || !project.is_object() || !settings.is_object() {
            return fail("Launch manifest requires a host, project and effective settings");
        }
        let manifest = Self {
            host: host.into(),
            project,
            settings,
            tools: registry.tools().cloned().collect(),
            version: 1,
        };
        if serde_json::to_vec(&manifest)?.len() > 4 * 1024 * 1024 {
            return fail("Launch manifest is too large");
        }
        Ok(manifest)
    }

    /// ID for this host's approval slot. A setting change replaces its approval.
    pub fn project_key(&self) -> Result<String> {
        Ok(sha(&serde_json::to_vec(&(&self.host, &self.project))?))
    }

    pub fn digest(&self) -> Result<String> {
        Ok(sha(&serde_json::to_vec(self)?))
    }
}

/// Optional independent veto evaluated against already validated arguments.
pub trait Reviewer {
    fn permits(&mut self, digest: &str, tool: &ToolSpec, arguments: &Value) -> Result<bool>;
}

/// A non-mutating check of application permissions before independent review.
/// The executor still enforces authority when it actually performs the action.
pub trait Preflight {
    fn validate(&self, tool: &ToolSpec, arguments: &Value) -> Result<()>;
}

pub struct GuardedExecutor<'a> {
    registry: &'a Registry,
    launch: String,
    inner: &'a mut dyn Executor,
    reviewer: Option<&'a mut dyn Reviewer>,
    preflight: Option<&'a dyn Preflight>,
}

impl<'a> GuardedExecutor<'a> {
    #[cfg(target_os = "linux")]
    pub fn new(
        registry: &'a Registry,
        manifest: &Manifest,
        approval: &crate::approval::Approved,
        inner: &'a mut dyn Executor,
        reviewer: Option<&'a mut dyn Reviewer>,
    ) -> Result<Self> {
        let launch = manifest.digest()?;
        if !approval.matches(&launch) || !registry.tools().eq(manifest.tools.iter()) {
            return fail("Tool registry differs from the approved launch");
        }
        Ok(Self {
            registry,
            launch,
            inner,
            reviewer,
            preflight: None,
        })
    }

    pub fn with_preflight(mut self, preflight: &'a dyn Preflight) -> Self {
        self.preflight = Some(preflight);
        self
    }
}

impl Executor for GuardedExecutor<'_> {
    fn execute(
        &mut self,
        call: &ToolCall,
        progress: &mut dyn FnMut(Value) -> Result<()>,
    ) -> Result<Value> {
        let (tool, arguments) = self.registry.validate_call(call)?;
        if let Some(preflight) = self.preflight {
            preflight.validate(tool, &arguments)?;
        }
        if let Some(reviewer) = &mut self.reviewer {
            let digest = sha(&serde_json::to_vec(&(
                &self.launch,
                &call.id,
                &call.name,
                &arguments,
            ))?);
            match reviewer.permits(&digest, tool, &arguments) {
                Ok(true) => {}
                Ok(false) => return fail("Independent reviewer denied this tool call"),
                Err(_) => return fail("Independent tool review failed; tool was not called"),
            }
        }
        self.inner.execute(call, progress)
    }
}
