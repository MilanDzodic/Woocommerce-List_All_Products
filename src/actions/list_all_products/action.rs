#[allow(unused_imports)]
use crate::standout::app::types::{AppError, ErrorCode, ActionContext};
use crate::client::ApiClient;
use serde_json::Value;

/// Get the ApiClient from context
#[allow(dead_code)]
fn client(context: &ActionContext) -> Result<ApiClient, AppError> {
    let connection_data: serde_json::Value =
        serde_json::from_str(&context.connection.serialized_data).map_err(|e| AppError {
            code: ErrorCode::Other,
            message: format!("Invalid connection configuration: {}", e),
        })?;
    ApiClient::new(&connection_data)
}

/// Get the input data from context
#[allow(dead_code)]
fn input_data(context: &ActionContext) -> Result<Value, AppError> {
    serde_json::from_str(&context.serialized_input).map_err(|e| AppError {
        code: ErrorCode::Other,
        message: format!("Invalid input data: {}", e),
    })
}

/// Execute the action
#[allow(dead_code)]
pub fn execute(context: ActionContext) -> Result<Value, AppError> {
    let client = client(&context)?;
    let input_data = input_data(&context)?;

    // Make HTTP request
    let endpoint = "/products".to_string();
    let query_params = build_query_parameters(&input_data)?;
    let full_endpoint = if query_params.is_empty() {
        endpoint
    } else {
        format!("{}?{}", endpoint, query_params)
    };
    let response = client.get(&full_endpoint)?;

    Ok(response)

}

/// Get the input_schema for this action
#[allow(dead_code)]
pub fn input_schema(_context: &ActionContext) -> Result<serde_json::Value, AppError> {
    let base_schema = include_str!("base_input_schema.json");
    let schema: serde_json::Value = serde_json::from_str(base_schema).unwrap();

    Ok(schema)
}

/// Get the output schema for this action
#[allow(dead_code)]
pub fn output_schema(_context: &ActionContext) -> Result<serde_json::Value, AppError> {
    let base_schema = include_str!("base_output_schema.json");
    let schema: serde_json::Value = serde_json::from_str(base_schema).unwrap();

    Ok(schema)
}

/// Add a query parameter to the query_parts vector if it exists in input_data
#[allow(dead_code)]
fn add_query_parameter(input_data: &Value, param_name: &str, query_parts: &mut Vec<String>) {
    if let Some(value) = input_data.get(param_name)
        && let Some(str_val) = value.as_str()
        && !str_val.is_empty() {
        query_parts.push(format!("{}={}", param_name, urlencoding::encode(str_val)));
    } else if let Some(value) = input_data.get(param_name)
        && let Some(int_val) = value.as_i64() {
        query_parts.push(format!("{}={}", param_name, int_val));
    } else if let Some(value) = input_data.get(param_name)
        && let Some(bool_val) = value.as_bool() {
        query_parts.push(format!("{}={}", param_name, bool_val));
    }
}

/// Build query parameters from input data
#[allow(dead_code)]
fn build_query_parameters(input_data: &Value) -> Result<String, AppError> {
    let mut query_parts = Vec::new();
    add_query_parameter(input_data, "context", &mut query_parts);
    add_query_parameter(input_data, "page", &mut query_parts);
    add_query_parameter(input_data, "per_page", &mut query_parts);
    add_query_parameter(input_data, "search", &mut query_parts);
    add_query_parameter(input_data, "after", &mut query_parts);
    add_query_parameter(input_data, "before", &mut query_parts);
    add_query_parameter(input_data, "modified_after", &mut query_parts);
    add_query_parameter(input_data, "modified_before", &mut query_parts);
    add_query_parameter(input_data, "dates_are_gmt", &mut query_parts);
    add_query_parameter(input_data, "exclude", &mut query_parts);
    add_query_parameter(input_data, "include", &mut query_parts);
    add_query_parameter(input_data, "offset", &mut query_parts);
    add_query_parameter(input_data, "order", &mut query_parts);
    add_query_parameter(input_data, "orderby", &mut query_parts);
    add_query_parameter(input_data, "parent", &mut query_parts);
    add_query_parameter(input_data, "parent_exclude", &mut query_parts);
    add_query_parameter(input_data, "slug", &mut query_parts);
    add_query_parameter(input_data, "status", &mut query_parts);
    add_query_parameter(input_data, "include_status", &mut query_parts);
    add_query_parameter(input_data, "exclude_status", &mut query_parts);
    add_query_parameter(input_data, "type", &mut query_parts);
    add_query_parameter(input_data, "include_types", &mut query_parts);
    add_query_parameter(input_data, "exclude_types", &mut query_parts);
    add_query_parameter(input_data, "sku", &mut query_parts);
    add_query_parameter(input_data, "featured", &mut query_parts);
    add_query_parameter(input_data, "category", &mut query_parts);
    add_query_parameter(input_data, "tag", &mut query_parts);
    add_query_parameter(input_data, "shipping_class", &mut query_parts);
    add_query_parameter(input_data, "attribute", &mut query_parts);
    add_query_parameter(input_data, "attribute_term", &mut query_parts);
    add_query_parameter(input_data, "tax_class", &mut query_parts);
    add_query_parameter(input_data, "on_sale", &mut query_parts);
    add_query_parameter(input_data, "min_price", &mut query_parts);
    add_query_parameter(input_data, "max_price", &mut query_parts);
    add_query_parameter(input_data, "stock_status", &mut query_parts);
    add_query_parameter(input_data, "virtual", &mut query_parts);
    add_query_parameter(input_data, "downloadable", &mut query_parts);

    Ok(query_parts.join("&"))
}



