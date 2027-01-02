use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

#[derive(Debug, PartialEq, Clone, Copy)]
pub(super) enum Access {
    Help,
    Read,
    Write,
}

pub(super) struct Action {
    pub name: &'static str,
    pub access: Access,
    description: &'static str,
    required: &'static [&'static str],
    optional: &'static [&'static str],
}

macro_rules! actions {
 ($( $name:literal, $access:ident, $description:literal, [$($req:literal),*], [$($opt:literal),*]; )+) => {
 pub(super) static ACTIONS:&[Action] = &[$(Action{name:$name,access:Access::$access, description:$description, required:&[$($req),*],optional:&[$($opt),*]}),+];
 }
}
actions! {
 "health", Read, "Check server health.", [], [];
 "version", Read, "Get server version.", [], [];
 "info", Read, "Get public server version and login options (Gotify 3).", [], [];
 "me", Read, "Get the current user.", [], [];
 "messages", Read, "List a page of messages, optionally for one app. Filter and offset apply within this page.", [], ["app_id","limit","since","offset","query"];
 "applications", Read, "List applications, optionally filtered by name substring.", [], ["name"];
 "clients", Read, "List clients without tokens.", [], [];
 "plugins", Read, "List plugin capabilities and enabled state without tokens.", [], [];
 "users", Read, "List Gotify users (admin only).", [], [];
 "user", Read, "Read one Gotify user (admin only).", ["user_id"], [];
 "status", Read, "Check local counters and upstream reachability.", [], [];
 "send", Write, "Send one push notification via the configured app.", ["message"], ["title","priority","extras"];
 "create_application", Write, "Create an application; its token is not returned over MCP.", ["name"], ["description","default_priority","sort_key"];
 "update_application", Write, "Edit supplied fields of an existing application.", ["app_id"], ["name","description","default_priority","sort_key"];
 "delete_application", Write, "Delete an application and its messages. Requires confirmation.", ["app_id"], ["confirm"];
 "upload_application_image", Write, "Replace an application image. Requires confirmation.", ["app_id","image_base64"], ["confirm"];
 "delete_application_image", Write, "Remove the image of one application. Requires confirmation.", ["app_id"], ["confirm"];
 "delete_application_messages", Write, "Delete messages for just one application. Requires confirmation.", ["app_id"], ["confirm"];
 "create_client", Write, "Create a client; its token is not returned over MCP.", ["name"], ["expires_after_inactivity_seconds"];
 "update_client", Write, "Rename a client and optionally set its inactivity expiry.", ["client_id","name"], ["expires_after_inactivity_seconds"];
 "delete_client", Write, "Delete one client. Requires confirmation.", ["client_id"], ["confirm"];
 "delete_message", Write, "Delete one message. Requires confirmation.", ["id"], ["confirm"];
 "delete_all_messages", Write, "Delete messages across all applications. Requires confirmation.", [], ["confirm"];
 "enable_plugin", Write, "Enable one plugin. Requires confirmation.", ["plugin_id"], ["confirm"];
 "disable_plugin", Write, "Disable one plugin. Requires confirmation.", ["plugin_id"], ["confirm"];
 "help", Help, "Show Gotify tool usage.", [], [];
}

fn properties() -> Value {
    json!({
    "image_base64":{"type":"string","description":"Base64-encoded PNG, GIF or JPEG, up to 45 KiB."},
    "message":{"type":"string","minLength":1,"description":"Notification body."},
    "title":{"type":"string","description":"Notification title."},
    "priority":{"type":"integer","description":"Notification priority, usually 0–10."},
    "extras":{"type":"object","description":"Optional free-form Gotify notification metadata object; do not include credentials."},
    "name":{"type":"string","description":"Client or application name."},
    "description":{"type":"string","description":"Application description."},
    "sort_key":{"type":"string","minLength":1,"description":"Gotify fractional ordering key."},
    "default_priority":{"type":"integer","description":"Application default priority."},
    "app_id":{"type":"integer","minimum":1,"description":"Application ID."},
    "client_id":{"type":"integer","minimum":1,"description":"Client ID."},
    "plugin_id":{"type":"integer","minimum":1,"description":"Plugin ID."},
    "user_id":{"type":"integer","minimum":1,"description":"User ID."},
    "id":{"type":"integer","minimum":1,"description":"Message ID."},
    "limit":{"type":"integer","minimum":1,"maximum":200,"default":50,"description":"Page size."},
    "since":{"type":"integer","minimum":0,"description":"Fetch messages with smaller IDs than this cursor."},
    "query":{"type":"string","description":"Case-insensitive match on message or title."},
    "offset":{"type":"integer","minimum":0,"description":"Skip matches within this page."},
    "expires_after_inactivity_seconds":{"type":"integer","minimum":0,"description":"Seconds before expiry; zero disables expiry. Omit to leave unchanged on update."},
    "confirm":{"type":"boolean","description":"Explicit approval, required unless destructive operations are globally allowed."}
    })
}

impl Action {
    fn fields(&self) -> impl Iterator<Item = &'static str> {
        self.required.iter().chain(self.optional).copied()
    }
    fn schema(&self, all: &Value) -> Value {
        let mut props = json!({});
        for field in self.fields() {
            props[field] = all[field].clone();
        }
        if self.required.contains(&"name") || self.name == "update_application" {
            props["name"]["minLength"] = json!(1);
        }
        let mut schema = json!({"type":"object","properties":props,"required":self.required,"additionalProperties":false});
        if self.name == "update_application" {
            schema["minProperties"] = json!(2);
        }
        schema
    }
}

pub(super) fn tool_definitions() -> Vec<Value> {
    let mut all = properties();
    let mut tools = Vec::new();
    all["action"] =
        json!({"type":"string","enum":ACTIONS.iter().map(|a|a.name).collect::<Vec<_>>()});
    tools.push(json!({"name":"gotify","description":"Legacy mixed-operation Gotify dispatcher. Prefer individual gotify_* tools for operation-specific arguments and safety hints.","inputSchema":{"type":"object","properties":all,"required":["action"]},"annotations":{"readOnlyHint":false,"destructiveHint":true},"outputSchema":super::output_schema::schema("gotify")}));
    for action in ACTIONS {
        let read_only = matches!(action.access, Access::Read | Access::Help);
        // Sends and creates are additive, not reads. Updating, replacing,
        // removing or toggling existing resources can change prior state.
        let additive = matches!(action.name, "send" | "create_application" | "create_client");
        tools.push(json!({
            "name":format!("gotify_{}",action.name),
            "description":action.description,
            "inputSchema":action.schema(&all),
            "outputSchema":super::output_schema::schema(action.name),
            "annotations":{"readOnlyHint":read_only,"destructiveHint":!read_only && !additive}
        }));
    }
    tools
}

// Resolve exactly once, before scope selection. An argument cannot override a tool name.
pub(super) fn resolve(name: &str, args: &Value) -> Result<&'static Action> {
    let legacy = name == "gotify";
    let key = if legacy {
        args["action"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("action is required"))?
    } else {
        name.strip_prefix("gotify_").unwrap_or("")
    };
    let Some(action) = ACTIONS.iter().find(|a| a.name == key) else {
        bail!("unknown gotify action or tool")
    };
    let schema = action.schema(&properties());
    for field in action.required {
        ensure!(args.get(field).is_some(), "{field} is required");
    }
    let fields = args
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("expected object"))?;
    for (field, v) in fields {
        if legacy && field == "action" {
            continue;
        }
        let p = &schema["properties"][field];
        let ok = match p["type"].as_str() {
            Some("integer") => v.as_i64().is_some_and(|n| {
                p["minimum"].as_i64().is_none_or(|low| n >= low)
                    && p["maximum"].as_i64().is_none_or(|high| n <= high)
            }),
            Some("string") => v
                .as_str()
                .is_some_and(|s| p["minLength"].is_null() || !s.trim().is_empty()),
            Some("object") => v.is_object(),
            Some("boolean") => v.is_boolean(),
            _ => bail!("unexpected argument for {}", action.name),
        };
        ensure!(ok, "invalid {field} for {}", action.name);
    }
    ensure!(
        action.name != "update_application"
            || action.optional.iter().any(|f| args.get(f).is_some()),
        "provide at least one application field"
    );
    Ok(action)
}
