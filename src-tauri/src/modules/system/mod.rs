use system_shutdown::{hibernate, logout, reboot, shutdown, sleep};

use crate::automation::matcher::MatchContext;
use crate::automation::modules::ModuleField;
use crate::db::models::AutomationRule;

pub fn fields(module_id: &str) -> Option<&'static [ModuleField]> {
    match module_id {
        "hibernate" | "logout" | "reboot" | "shutdown" | "sleep" => Some(&[]),
        _ => None,
    }
}

pub fn execute(
    module_id: &str,
    _rule: &AutomationRule,
    _context: &MatchContext,
) -> Result<(), String> {
    match module_id {
        "hibernate" => hibernate().map_err(|error| format!("Failed to hibernate machine: {error}")),

        "logout" => logout().map_err(|error| format!("Failed to log out user: {error}")),

        "reboot" => reboot().map_err(|error| format!("Failed to reboot machine: {error}")),

        "shutdown" => shutdown().map_err(|error| format!("Failed to shut down machine: {error}")),

        "sleep" => sleep().map_err(|error| format!("Failed to put machine to sleep: {error}")),

        _ => Err(format!("Unknown system module: {module_id}")),
    }
}
