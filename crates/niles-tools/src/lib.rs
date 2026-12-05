//! niles-tools — LLM tool definitions, dispatch, and registry.
//!
//! Composes existing primitives (`DeviceRegistry`, `MqttPublisher`,
//! `format_set_command`, `niles_llm` wire types) into the concrete
//! tool surface the Tier-1 LLM can call. See `builtin` for the five
//! built-ins this crate ships with.

pub mod announce;
pub mod automations;
pub mod builtin;
pub mod config;
pub mod datetime;
pub mod effect;
pub mod error;
pub mod escalate;
pub mod groceries;
pub mod history;
pub mod list_recent_notifications;
pub mod mcp;
pub mod nemlig;
pub mod presence;
pub mod registry;
pub mod relevance;
pub mod scenes;
pub mod skill;
pub mod tool;
pub mod weather;
pub mod web_search;

pub use announce::{AnnounceTool, register_announce_tool};
pub use automations::register_automation_tools;
pub use builtin::{
    Background, CancelTimer, ExplainDeviceState, GetDeviceState, GetTimerRemaining, ListAllDevices,
    ListDevicesInRoom, ListTimers, LookUpCapability, MemoryTool, SetDevice, SetLightEffect,
    background_registry, default_registry, register_memory_tools, register_timer_tools,
};
pub use config::{GetConfig, ResetConfig, UndoConfigChange, UpdateConfig, register_config_tools};
pub use datetime::{CurrentDatetimeTool, register_datetime_tool};
pub use effect::Effect;
pub use error::{Error, Result};
pub use escalate::{EscalateToTier2Tool, register_escalate_tool};
pub use groceries::{
    AddToGroceryList, ReadGroceryList, RemoveFromGroceryList, register_grocery_tools,
};
pub use history::{
    DeviceStateSnapshotAt, QueryCommandHistory, QueryDeviceStateHistory, register_history_tools,
    register_state_history_tools,
};
pub use list_recent_notifications::{
    ListRecentNotificationsTool, register_list_recent_notifications_tool,
};
pub use nemlig::register_nemlig_tools;
pub use presence::{GetPresenceTool, SetPresenceTool, register_presence_tools};

/// Register both notification tools (announce + list_recent) on a registry.
pub fn register_notification_tools(
    reg: &mut ToolRegistry,
    center: std::sync::Arc<niles_notifications::NotificationCenter>,
) {
    register_announce_tool(reg, center.clone());
    register_list_recent_notifications_tool(reg, center);
}
pub use registry::{DynamicTools, ToolRegistry};
pub use scenes::ApplyScene;
pub use skill::{
    DeleteSkillTool, ListSkillsTool, MintSkillTool, PatchSkillTool, RetireSkillTool, ViewSkillTool,
    Viewed, register_background_skill_tools, register_skill_tools,
};
pub use tool::{Tool, ToolDescriptor};
pub use weather::{WeatherTool, register_weather_tools};
pub use web_search::{Search, WebSearchTool, register_web_tools};
