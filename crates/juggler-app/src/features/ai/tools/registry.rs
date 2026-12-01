//! ADR-0040 §3.2: the one registry, built at start from every module's
//! contribution in one place ([`register_all`]), like the engines'
//! registry and the scheduler's handlers: a new tool is one
//! [`super::TypedTool`] in its owning module and one line here. Names are
//! unique (a duplicate is refused, and a test holds it). The registry
//! holds `Access::Read` and `Access::Draft` tools only; ADR-0034 §8's act
//! registry stays a separate one, not built.

use std::sync::{Arc, OnceLock};

use super::{Access, AgentTool, ToolSpec};

/// The registry.
#[derive(Default)]
pub struct ToolRegistry {
    tools: Vec<Box<dyn AgentTool>>,
}

impl std::fmt::Debug for ToolRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries(self.tools.iter().map(|t| t.spec().name))
            .finish()
    }
}

impl ToolRegistry {
    /// Adds `tool`.
    ///
    /// # Errors
    ///
    /// Its name is taken already, or isn't snake case.
    pub fn add(&mut self, tool: impl AgentTool + 'static) -> Result<(), String> {
        let name = tool.spec().name;
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(format!("tool name {name:?} isn't snake case"));
        }
        if self.get(name).is_some() {
            return Err(format!("tool {name:?} is registered twice"));
        }
        // The type holds Read and Draft only; this is the place a third
        // access would have to be let in (0.6, D-165).
        debug_assert!(matches!(tool.spec().access, Access::Read | Access::Draft));
        self.tools.push(Box::new(tool));
        Ok(())
    }

    /// The tool named `name`.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&dyn AgentTool> {
        self.tools
            .iter()
            .find(|t| t.spec().name == name)
            .map(AsRef::as_ref)
    }

    /// Every tool's spec, in registration order.
    pub fn specs(&self) -> impl Iterator<Item = &ToolSpec> {
        self.tools.iter().map(|t| t.spec())
    }

    /// How many tools it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tools.len()
    }

    /// It holds none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }
}

/// Every module's tools, in one place.
///
/// # Errors
///
/// A name registered twice (a debug build and a test fail on it).
pub fn register_all() -> Result<ToolRegistry, String> {
    let mut registry = ToolRegistry::default();
    crate::features::bot::tools::contribute(&mut registry)?;
    Ok(registry)
}

/// The app's registry, built once.
#[must_use]
pub fn shared() -> Arc<ToolRegistry> {
    static SHARED: OnceLock<Arc<ToolRegistry>> = OnceLock::new();
    Arc::clone(SHARED.get_or_init(|| {
        let registry = register_all();
        debug_assert!(registry.is_ok(), "{registry:?}");
        Arc::new(registry.unwrap_or_default())
    }))
}
