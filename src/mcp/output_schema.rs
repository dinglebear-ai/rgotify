//! Output descriptors share the same projections as the wire response.
use serde_json::{Value, json};

fn object(properties: Value, required: &[&str]) -> Value {
    json!({"type":"object","properties":properties,"required":required,"additionalProperties":true})
}

fn array(items: Value) -> Value {
    json!({"type":"array","items":items})
}

fn string() -> Value {
    json!({"type":"string"})
}
fn integer() -> Value {
    json!({"type":"integer"})
}
fn boolean() -> Value {
    json!({"type":"boolean"})
}
fn nullable(schema: Value) -> Value {
    json!({"anyOf":[schema,{"type":"null"}]})
}

fn fallback() -> Value {
    json!({"type":"object","properties":{"unstructured":{"description":"Unexpected upstream response shape; original JSON is retained without claiming it matches the typed fields."}},"required":["unstructured"],"additionalProperties":false})
}

fn union(mut variants: Vec<Value>) -> Value {
    variants.push(fallback());
    json!({"type":"object","anyOf":variants})
}

// Keep legacy text payloads unchanged. The object-only MCP structured result
// uses a named list wrapper for upstream arrays, or explicit unstructured
// fallback rather than asserting types the upstream response did not satisfy.
pub(super) fn structured(name: &str, value: &Value) -> Value {
    let candidate = if value.is_object() {
        value.clone()
    } else if value.is_array() {
        match list_key(name) {
            Some(key) => json!({key: value}),
            None => json!({"unstructured":value}),
        }
    } else {
        json!({"unstructured":value})
    };
    if conforms(&schema(name), &candidate) {
        candidate
    } else {
        json!({"unstructured":value})
    }
}

// All schemas below use only this small audited JSON Schema subset. This
// check prevents unvalidated upstream data from contradicting advertised
// types, without altering the pre-existing text response or doing network I/O.
fn conforms(schema: &Value, value: &Value) -> bool {
    if let Some(kind) = schema["type"].as_str() {
        let valid = match kind {
            "object" => value.is_object(),
            "array" => value.is_array(),
            "string" => value.is_string(),
            "integer" => value.as_i64().is_some() || value.as_u64().is_some(),
            "number" => value.is_number(),
            "boolean" => value.is_boolean(),
            "null" => value.is_null(),
            _ => false,
        };
        if !valid {
            return false;
        }
    }
    if let Some(variants) = schema["anyOf"].as_array()
        && !variants.iter().any(|s| conforms(s, value))
    {
        return false;
    }
    if let Some(obj) = value.as_object() {
        if let Some(required) = schema["required"].as_array()
            && !required
                .iter()
                .all(|k| k.as_str().is_some_and(|key| obj.contains_key(key)))
        {
            return false;
        }
        let properties = schema["properties"].as_object();
        for (key, item) in obj {
            if let Some(prop) = properties.and_then(|p| p.get(key)) {
                if !conforms(prop, item) {
                    return false;
                }
            } else if schema["additionalProperties"] == false {
                return false;
            }
        }
    }
    if let Some(items) = value.as_array()
        && let Some(item_schema) = schema.get("items")
        && !items.iter().all(|item| conforms(item_schema, item))
    {
        return false;
    }
    true
}
fn list_key(name: &str) -> Option<&'static str> {
    match name {
        "applications" => Some("applications"),
        "clients" => Some("clients"),
        "plugins" => Some("plugins"),
        "users" => Some("users"),
        _ => None,
    }
}

fn record(fields: Value) -> Value {
    object(fields, &["id"])
}

fn message() -> Value {
    record(
        json!({"id":integer(),"appid":integer(),"message":string(),"title":nullable(string()),
        "priority":integer(),"date":string(),"extras":{"type":"object","additionalProperties":true}}),
    )
}
fn application() -> Value {
    record(
        json!({"id":integer(),"name":string(),"description":string(),"defaultPriority":integer(),
        "image":nullable(string()),"sortKey":nullable(string())}),
    )
}
fn client() -> Value {
    record(
        json!({"id":integer(),"name":string(),"lastUsed":nullable(string()),"expiresAfterInactivitySeconds":nullable(integer())}),
    )
}
fn user() -> Value {
    record(json!({"id":integer(),"name":string(),"admin":boolean()}))
}
fn plugin() -> Value {
    record(
        json!({"id":integer(),"name":string(),"enabled":boolean(),"version":string(),"capabilities":array(string())}),
    )
}

fn listed(key: &str, item: Value) -> Value {
    object(
        json!({key:array(item),"total":integer(),"hint":string(),"filter_name":string()}),
        &[key],
    )
}

fn status() -> Value {
    object(
        json!({
            "status":string(),
            "server":object(json!({"version":string(),"uptime_secs":integer(),"pid":integer(),"data_dir":string()}),&["version","uptime_secs","pid","data_dir"]),
            "config":object(json!({"host":string(),"port":integer(),"auth_mode":string()}),&["host","port","auth_mode"]),
            "counters":object(json!({"requests_total":integer(),"errors_total":integer(),"upstream_calls":integer(),"upstream_errors":integer()}),&["requests_total","errors_total","upstream_calls","upstream_errors"]),
            "upstream":object(json!({"reachable":boolean()}),&["reachable"])
        }),
        &["status", "server", "config", "counters", "upstream"],
    )
}
fn ack() -> Value {
    object(json!({"status":string()}), &["status"])
}

fn known(name: &str) -> Value {
    match name {
        "help" => object(json!({"help":string()}), &["help"]),
        "health" => object(
            json!({"status":string(),"reason":string(),"database":string(),"health":string()}),
            &["status"],
        ),
        "version" => object(
            json!({"version":string(),"commit":string(),"buildDate":string()}),
            &["version"],
        ),
        "info" => object(
            json!({"version":string(),"registration":boolean(),"loginOptions":array(json!({}))}),
            &[],
        ),
        "me" | "user" => user(),
        "users" => listed("users", user()),
        "plugins" => listed("plugins", plugin()),
        "applications" => listed("applications", application()),
        "clients" => listed("clients", client()),
        "messages" => object(
            json!({
                "messages":array(message()),"total":integer(),"limit":integer(),"offset":integer(),
                "has_more":boolean(),"next_since":nullable(integer()),"next_offset":integer()
            }),
            &[
                "messages",
                "total",
                "limit",
                "offset",
                "has_more",
                "next_since",
                "next_offset",
            ],
        ),
        "send" => message(),
        "create_application" | "update_application" | "upload_application_image" => application(),
        "create_client" | "update_client" => client(),
        "delete_application"
        | "delete_application_image"
        | "delete_application_messages"
        | "delete_client"
        | "delete_message"
        | "delete_all_messages"
        | "enable_plugin"
        | "disable_plugin" => ack(),
        "status" => status(),
        _ => fallback(),
    }
}

pub(super) fn schema(name: &str) -> Value {
    if name == "gotify" {
        union(
            super::schemas::ACTIONS
                .iter()
                .map(|action| known(action.name))
                .collect(),
        )
    } else {
        union(vec![known(name)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn list_wrapper_and_unexpected_shapes_match_schema() {
        let list = json!([{"id":7,"name":"fixture"}]);
        let result = structured("applications", &list);
        assert_eq!(result, json!({"applications":list}));
        assert!(conforms(&schema("applications"), &result));
        assert!(conforms(&schema("gotify"), &result));
        let raw = json!({"id":"invalid type"});
        let result = structured("user", &raw);
        assert_eq!(result, json!({"unstructured":raw}));
        assert!(conforms(&schema("user"), &result));
        assert!(!conforms(&schema("user"), &raw));
    }
}
