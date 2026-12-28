//! OpenAPI 3.1 contract of the API (`doc/technical/openapi.yaml`, copied into
//! `backend/testdata/`) and check of an exchange in the shape of the golden files
//! (`backend/testdata/golden/api/<language>/*.json`: request, HTTP status, Content-Type, body)
//! against the operation of its method and path.
//!
//! The schemas are validated by hand (module `schema`): the contract uses a small subset of JSON
//! Schema 2020-12, and no code is generated from it. A path absent from the contract must answer
//! like `components/responses/UnknownRoute` (404), a method absent from a path like
//! `components/responses/MethodNotAllowed` (405).
//!
//! Behind the `contract` feature, which only the tests enable: the router of this crate is
//! compared with it, and `d2r-server` replays the golden files through it.

use std::collections::BTreeSet;
use std::fmt;

use serde_json::{Map, Value};

mod schema;

use schema::{escape, location};

/// HTTP methods of the operations, as written in the contract.
const METHODS: [&str; 5] = ["get", "put", "post", "patch", "delete"];

/// Media type of the request bodies.
const JSON: &str = "application/json";

/// Bound on the `$ref`s followed from a parameter, a request body or a response.
const MAX_REFERENCES: usize = 10;

/// Marker of the saves folder in the strings of the golden files.
const SAVES_DIR: &str = "<SAVES_DIR>";

/// Plausible saves folder in place of [`SAVES_DIR`] (forward slashes: it is replaced in JSON
/// text too).
const SAVES_DIR_VALUE: &str = "C:/Users/player/Saved Games/Diablo II Resurrected";

/// Markers of the values that depend on the time or the machine (`d2r_replay::normalise`).
const MARKERS: [&str; 3] = ["<TIMESTAMP>", "<DURATION>", "<REVISION>"];

/// The contract, read from its YAML text.
pub struct Contract {
    root: Value,
    /// Base path of the routes (`servers[0].url`, e.g. `/api`; empty if absent).
    base_path: String,
    /// `paths` of the contract, by path template (`/folders/{name}`).
    paths: Map<String, Value>,
}

/// The contract cannot be read, or one of its schemas is invalid.
#[derive(Debug)]
pub struct ContractError(String);

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ContractError {}

/// Path of the contract that a request path matches, with its path parameters.
struct Route<'c> {
    template: &'c str,
    params: Vec<(&'c str, String)>,
}

impl Contract {
    /// Reads the contract from its YAML text.
    pub fn parse(yaml: &str) -> Result<Self, ContractError> {
        // OpenAPI 3.1 is YAML 1.2: only `true` and `false` are booleans.
        let options = serde_saphyr::options! { strict_booleans: true };
        let root: Value = serde_saphyr::from_str_with_options(yaml, options)
            .map_err(|error| ContractError(format!("openapi.yaml: {error}")))?;
        let base_path = root
            .pointer("/servers/0/url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let paths = root["paths"].as_object().cloned().unwrap_or_default();
        Ok(Contract {
            root,
            base_path,
            paths,
        })
    }

    /// Operations of the contract, as `GET /api/status`.
    pub fn operations(&self) -> BTreeSet<String> {
        self.paths
            .iter()
            .flat_map(|(template, item)| {
                METHODS
                    .iter()
                    .filter(|method| item.get(**method).is_some())
                    .map(move |method| self.operation(method, template))
            })
            .collect()
    }

    /// Error codes of the contract: the `enum` of `components/schemas/ErrorCode`.
    pub fn error_codes(&self) -> BTreeSet<String> {
        strings(self.at("/components/schemas/ErrorCode/enum"))
    }

    /// Error codes that the contract cites anywhere: the `const` or the `enum` of a `code`
    /// property (`properties: { code: { const: NOT_FOUND } }` of a response).
    pub fn cited_error_codes(&self) -> BTreeSet<String> {
        let mut codes = BTreeSet::new();
        cited_codes(&self.root, &mut codes);
        codes
    }

    /// Operation of the contract exercised by an exchange, or `None` (path or method absent
    /// from the contract).
    pub fn operation_of(&self, exchange: &Value) -> Option<String> {
        let request = &exchange["request"];
        let method = request["method"]
            .as_str()
            .unwrap_or_default()
            .to_lowercase();
        let route = self.route(request["path"].as_str().unwrap_or_default())?;
        self.paths[route.template]
            .get(&method)
            .map(|_| self.operation(&method, route.template))
    }

    /// Deviations of an exchange from the contract: empty if it complies. Each one names the
    /// JSON pointer of the faulty value (`/items/0/item/tier`) and the broken rule. A request
    /// outside the contract is a deviation only if the server did not refuse it (4xx status).
    pub fn check(&self, exchange: &Value) -> Result<Vec<String>, ContractError> {
        let request = &exchange["request"];
        let response = &exchange["response"];
        let method = request["method"]
            .as_str()
            .unwrap_or_default()
            .to_lowercase();
        let status = response["status"].as_u64().unwrap_or_default();
        let mut errors = Vec::new();
        let response_pointer = match self.route(request["path"].as_str().unwrap_or_default()) {
            None => {
                expect_status(&mut errors, status, 404, "route absent from the contract");
                "/components/responses/UnknownRoute".to_owned()
            }
            Some(route) if self.paths[route.template].get(&method).is_none() => {
                let why = format!(
                    "method absent from the contract for {}{}",
                    self.base_path, route.template
                );
                expect_status(&mut errors, status, 405, &why);
                "/components/responses/MethodNotAllowed".to_owned()
            }
            Some(route) => {
                let operation = format!("/paths/{}/{method}", escape(route.template));
                let request_errors = self.check_request(&operation, &route, request)?;
                if !request_errors.is_empty() && status / 100 != 4 {
                    let errors_text = request_errors.join("; ");
                    errors.push(format!(
                        "request outside the contract, but status {status}: {errors_text}"
                    ));
                }
                let pointer = format!("{operation}/responses/{status}");
                if self.root.pointer(&pointer).is_none() {
                    let operation = self.operation(&method, route.template);
                    errors.push(format!("HTTP status {status} not declared for {operation}"));
                    return Ok(errors);
                }
                pointer
            }
        };
        self.check_response(&mut errors, &response_pointer, response)?;
        Ok(errors)
    }

    /// Deviations of a request (parameters, body) from the operation at `operation`.
    fn check_request(
        &self,
        operation: &str,
        route: &Route,
        request: &Value,
    ) -> Result<Vec<String>, ContractError> {
        let mut errors = Vec::new();
        let no_params = Map::new();
        let query = request["params"].as_object().unwrap_or(&no_params);
        let mut declared = BTreeSet::new();
        let path_item = format!("/paths/{}", escape(route.template));
        for owner in [path_item.as_str(), operation] {
            let count = self
                .at(&format!("{owner}/parameters"))
                .as_array()
                .map_or(0, Vec::len);
            for index in 0..count {
                let pointer = self.resolve(&format!("{owner}/parameters/{index}"));
                let parameter = self.at(&pointer);
                let name = parameter["name"].as_str().unwrap_or_default();
                let value = if parameter["in"] == "path" {
                    route
                        .params
                        .iter()
                        .find(|(param, _)| *param == name)
                        .map(|(_, value)| value.as_str())
                } else {
                    declared.insert(name);
                    query.get(name).and_then(Value::as_str)
                };
                match value {
                    None => {
                        if parameter["required"] == true {
                            errors.push(format!("required parameter missing: {name}"));
                        }
                    }
                    Some(value) => {
                        let typed = typed(value, &parameter["schema"]);
                        for violation in self.validate(&format!("{pointer}/schema"), &typed)? {
                            errors.push(format!("parameter {name} {violation}"));
                        }
                    }
                }
            }
        }
        for name in query.keys() {
            if !declared.contains(name.as_str()) {
                errors.push(format!("undeclared parameter: {name}"));
            }
        }
        let body = &request["body"];
        let body_pointer = self.resolve(&format!("{operation}/requestBody"));
        let request_body = self.at(&body_pointer);
        if request_body.is_null() {
            if !body.is_null() {
                errors.push("request body not expected".to_owned());
            }
            return Ok(errors);
        }
        let Some(text) = body.as_str() else {
            if request_body["required"] == true {
                errors.push("required request body missing".to_owned());
            }
            return Ok(errors);
        };
        let Ok(json) = serde_json::from_str::<Value>(&text.replace(SAVES_DIR, SAVES_DIR_VALUE))
        else {
            errors.push("request body: malformed JSON".to_owned());
            return Ok(errors);
        };
        let schema = format!("{body_pointer}/content/{}/schema", escape(JSON));
        for violation in self.validate(&schema, &json)? {
            errors.push(format!("request body {violation}"));
        }
        Ok(errors)
    }

    /// Deviations of a response (Content-Type, body) from the response object at `pointer`.
    fn check_response(
        &self,
        errors: &mut Vec<String>,
        pointer: &str,
        response: &Value,
    ) -> Result<(), ContractError> {
        let pointer = self.resolve(pointer);
        let content_type = response["contentType"].as_str();
        let body = with_markers(&response["body"]);
        let Some(content) = self.at(&pointer)["content"].as_object() else {
            if !body.is_null() || content_type.is_some() {
                errors.push("response without body expected".to_owned());
            }
            return Ok(());
        };
        let Some(content_type) =
            content_type.filter(|content_type| content.contains_key(*content_type))
        else {
            let expected: Vec<&String> = content.keys().collect();
            let found = &response["contentType"];
            errors.push(format!(
                "Content-Type {found} not declared (expected: {expected:?})"
            ));
            return Ok(());
        };
        leftover_markers(&body, "", errors);
        let schema = format!("{pointer}/content/{}/schema", escape(content_type));
        errors.extend(self.validate(&schema, &body)?);
        Ok(())
    }

    /// Violations of `instance` against the schema at `pointer`.
    fn validate(&self, pointer: &str, instance: &Value) -> Result<Vec<String>, ContractError> {
        schema::validate(&self.root, pointer, instance).map_err(ContractError)
    }

    /// Value at a JSON pointer of the contract (`null` if there is none).
    fn at(&self, pointer: &str) -> &Value {
        self.root.pointer(pointer).unwrap_or(&Value::Null)
    }

    /// Follows the internal `$ref`s (`#/components/...`) from `pointer` to the object they
    /// designate, at most [`MAX_REFERENCES`] times (a cycle stops there).
    fn resolve(&self, pointer: &str) -> String {
        let mut current = pointer.to_owned();
        for _ in 0..MAX_REFERENCES {
            match self.at(&current)["$ref"].as_str() {
                Some(target) => current = target.trim_start_matches('#').to_owned(),
                None => break,
            }
        }
        current
    }

    /// `GET /api/folders/{name}`.
    fn operation(&self, method: &str, template: &str) -> String {
        format!("{} {}{template}", method.to_uppercase(), self.base_path)
    }

    /// Path of the contract matched by a request path (`/api/folders/Old` matches
    /// `/folders/{name}`), or `None`. A parameter takes a whole, non-empty segment.
    fn route(&self, path: &str) -> Option<Route<'_>> {
        let relative = path.strip_prefix(&self.base_path)?;
        self.paths.keys().find_map(|template| {
            let segments: Vec<&str> = relative.split('/').collect();
            let expected: Vec<&str> = template.split('/').collect();
            if segments.len() != expected.len() {
                return None;
            }
            let mut params = Vec::new();
            for (segment, expected) in segments.into_iter().zip(expected) {
                match expected
                    .strip_prefix('{')
                    .and_then(|name| name.strip_suffix('}'))
                {
                    Some(name) if !segment.is_empty() => params.push((name, segment.to_owned())),
                    None if segment == expected => {}
                    _ => return None,
                }
            }
            Some(Route {
                template: template.as_str(),
                params,
            })
        })
    }
}

/// The strings of `values`, an array (none if it is not one).
fn strings(values: &Value) -> BTreeSet<String> {
    values
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

/// Adds to `codes` the `const` and the `enum` of each `code` property inside `value`.
fn cited_codes(value: &Value, codes: &mut BTreeSet<String>) {
    match value {
        Value::Object(object) => {
            if let Some(code) = object
                .get("properties")
                .and_then(|properties| properties.get("code"))
            {
                codes.extend(strings(&code["enum"]));
                codes.extend(code["const"].as_str().map(str::to_owned));
            }
            object.values().for_each(|value| cited_codes(value, codes));
        }
        Value::Array(values) => values.iter().for_each(|value| cited_codes(value, codes)),
        _ => {}
    }
}

fn expect_status(errors: &mut Vec<String>, status: u64, expected: u64, why: &str) {
    if status != expected {
        errors.push(format!(
            "{why}: HTTP status {expected} expected, {status} received"
        ));
    }
}

/// Value of a query or path parameter in the type of its schema (text if it does not convert).
fn typed(value: &str, schema: &Value) -> Value {
    match schema["type"].as_str() {
        Some("integer") => value
            .parse::<i64>()
            .map_or_else(|_| Value::from(value), Value::from),
        Some("boolean") => value
            .parse::<bool>()
            .map_or_else(|_| Value::from(value), Value::from),
        _ => Value::from(value),
    }
}

/// Plausible value of the real type of a field that the golden files normalise by a marker.
fn marker_value(field: &str) -> Option<Value> {
    match field {
        "scannedAt" => Some(Value::from(1_767_225_600_000_i64)),
        "startedAt" | "timestamp" => Some(Value::from("2026-01-01T00:00:00.000Z")),
        "durationMs" => Some(Value::from(136)),
        "revision" | "fingerprint" => Some(Value::from("13a495f17d0471ce")),
        _ => None,
    }
}

/// Copy of a body where each marker of a normalised field becomes a plausible value of its type,
/// and the saves folder a plausible path.
fn with_markers(value: &Value) -> Value {
    match value {
        Value::Object(members) => Value::Object(
            members
                .iter()
                .map(|(name, member)| {
                    let marker = member.as_str().filter(|text| MARKERS.contains(text));
                    let typed = marker.and(marker_value(name));
                    (name.clone(), typed.unwrap_or_else(|| with_markers(member)))
                })
                .collect(),
        ),
        Value::Array(elements) => Value::Array(elements.iter().map(with_markers).collect()),
        Value::String(text) => Value::from(text.replace(SAVES_DIR, SAVES_DIR_VALUE)),
        other => other.clone(),
    }
}

/// A marker left in place (field that the golden files do not normalise) is a deviation.
fn leftover_markers(value: &Value, path: &str, errors: &mut Vec<String>) {
    match value {
        Value::Object(members) => {
            for (name, member) in members {
                leftover_markers(member, &format!("{path}/{}", escape(name)), errors);
            }
        }
        Value::Array(elements) => {
            for (index, element) in elements.iter().enumerate() {
                leftover_markers(element, &format!("{path}/{index}"), errors);
            }
        }
        Value::String(text) if MARKERS.contains(&text.as_str()) => {
            errors.push(format!(
                "{}: marker {text} on a field that is not normalized",
                location(path)
            ));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use d2r_test_tag::tag;
    use serde_json::json;

    /// A small contract in the shape of `openapi.yaml`.
    const YAML: &str = r#"
openapi: 3.1.0
servers:
  - url: /api
paths:
  /status:
    get:
      responses:
        '200':
          description: state
          content:
            application/json:
              schema:
                type: object
                required: [scannedAt]
                properties:
                  scannedAt: { type: integer }
                  savesDir: { type: string, pattern: '^C:/' }
  /rescan:
    post:
      requestBody:
        content:
          application/json:
            schema: true
      responses:
        '200': { $ref: '#/components/responses/Ok' }
  /items:
    get:
      parameters:
        - name: q
          in: query
          required: true
          schema: { type: string }
        - $ref: '#/components/parameters/Page'
        - name: ethereal
          in: query
          schema: { type: boolean }
        - $ref: '#/components/parameters/Loop'
      responses:
        '200': { $ref: '#/components/responses/Ok' }
        '400': { $ref: '#/components/responses/Ok' }
  /folders/{name}:
    parameters:
      - name: name
        in: path
        required: true
        schema: { $ref: '#/components/schemas/FolderName' }
    patch:
      requestBody:
        required: true
        content:
          application/json:
            schema:
              type: object
              additionalProperties: false
              properties: { newName: { type: string, pattern: '^C:/' } }
      responses:
        '200': { $ref: '#/components/responses/Ok' }
        '400': { $ref: '#/components/responses/Ok' }
    delete:
      responses:
        '204':
          description: deleted, no body
components:
  parameters:
    Page:
      name: page
      in: query
      schema: { type: integer }
    Loop: { $ref: '#/components/parameters/Loop' }
  responses:
    Ok:
      description: anything
      content:
        application/json:
          schema: true
    UnknownRoute:
      description: unknown route
      content:
        application/json:
          schema: { properties: { status: { const: 404 } } }
    MethodNotAllowed:
      description: method not allowed
      content:
        application/json:
          schema: { properties: { status: { const: 405 } } }
  schemas:
    FolderName: { type: string, pattern: '^[a-z]+$' }
"#;

    fn contract() -> Contract {
        Contract::parse(YAML).unwrap()
    }

    /// Golden exchange: `method path`, query parameters, request body (JSON text or `null`),
    /// HTTP status and response body.
    fn exchange(
        method: &str,
        path: &str,
        params: Value,
        body: Value,
        status: u16,
        response: Value,
    ) -> Value {
        json!({
            "request": { "method": method, "path": path, "params": params, "body": body },
            "response": { "status": status, "contentType": "application/json", "body": response }
        })
    }

    #[tag(unit)]
    #[test]
    fn operations_are_the_methods_of_each_path_under_the_base_path() {
        let operations: Vec<String> = contract().operations().into_iter().collect();
        assert_eq!(
            operations,
            [
                "DELETE /api/folders/{name}",
                "GET /api/items",
                "GET /api/status",
                "PATCH /api/folders/{name}",
                "POST /api/rescan"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_contract_without_servers_serves_its_paths_from_the_root() {
        let contract = Contract::parse("paths: { /status: { get: {} } }").unwrap();
        assert_eq!(
            contract.operations().into_iter().collect::<Vec<_>>(),
            ["GET /status"]
        );
    }

    /// A contract whose error codes are `NOT_FOUND` and `IO_ERROR`, its responses citing
    /// `NOT_FOUND`, `IO_ERROR` and `GONE`.
    const ERRORS_YAML: &str = r#"
paths:
  /status:
    get:
      responses:
        '404':
          description: unknown
          content:
            application/json:
              schema:
                allOf:
                  - $ref: '#/components/schemas/ApiError'
                  - properties: { code: { const: NOT_FOUND } }
        '500':
          description: failure
          content:
            application/json:
              schema:
                allOf:
                  - $ref: '#/components/schemas/ApiError'
                  - properties: { code: { enum: [IO_ERROR, GONE] } }
components:
  schemas:
    ApiError:
      properties:
        code: { $ref: '#/components/schemas/ErrorCode' }
    ErrorCode:
      type: string
      enum:
        - NOT_FOUND # 404
        - IO_ERROR  # 500
"#;

    #[tag(unit)]
    #[test]
    fn the_error_codes_are_the_enum_of_the_error_code_schema() {
        let contract = Contract::parse(ERRORS_YAML).unwrap();
        assert_eq!(
            contract.error_codes().into_iter().collect::<Vec<_>>(),
            ["IO_ERROR", "NOT_FOUND"]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_cited_error_codes_are_the_const_and_the_enum_of_each_code_property() {
        let contract = Contract::parse(ERRORS_YAML).unwrap();
        assert_eq!(
            contract.cited_error_codes().into_iter().collect::<Vec<_>>(),
            ["GONE", "IO_ERROR", "NOT_FOUND"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_contract_without_error_code_schema_has_no_error_code() {
        assert_eq!(contract().error_codes(), BTreeSet::new());
    }

    #[tag(unit)]
    #[test]
    fn a_contract_that_is_not_yaml_is_an_error() {
        let error = Contract::parse("paths: [").err().unwrap();
        assert!(error.to_string().starts_with("openapi.yaml: "), "{error}");
    }

    #[tag(unit)]
    #[test]
    fn operation_of_an_exchange_matches_its_method_and_path() {
        let contract = contract();
        let of = |method, path| {
            contract.operation_of(&exchange(
                method,
                path,
                json!({}),
                json!(null),
                200,
                json!(null),
            ))
        };
        assert_eq!(of("GET", "/api/status").as_deref(), Some("GET /api/status"));
        assert_eq!(
            of("PATCH", "/api/folders/old").as_deref(),
            Some("PATCH /api/folders/{name}")
        );
        assert_eq!(
            of("DELETE", "/api/folders/old").as_deref(),
            Some("DELETE /api/folders/{name}")
        );
        assert_eq!(of("PUT", "/api/status"), None);
        assert_eq!(of("GET", "/api/nothing"), None);
        assert_eq!(of("GET", "/status"), None);
        assert_eq!(of("GET", "/api/status/more"), None);
        assert_eq!(of("PATCH", "/api/folders/"), None);
        assert_eq!(of("PATCH", "/api/folders"), None);
        assert_eq!(of("PATCH", "/api/files/old"), None);
    }

    /// Deviations of an exchange from the small contract.
    fn check(exchange: Value) -> Vec<String> {
        contract().check(&exchange).unwrap()
    }

    #[tag(unit)]
    #[test]
    fn a_complying_exchange_has_no_deviation() {
        let status = exchange(
            "GET",
            "/api/status",
            json!({}),
            json!(null),
            200,
            json!({ "scannedAt": 1 }),
        );
        assert_eq!(check(status), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_route_answers_like_unknown_route() {
        let unknown = |status, body| {
            check(exchange(
                "GET",
                "/api/nothing",
                json!({}),
                json!(null),
                status,
                body,
            ))
        };
        assert_eq!(unknown(404, json!({ "status": 404 })), [""; 0]);
        assert_eq!(
            unknown(200, json!({ "status": 200 })),
            [
                "route absent from the contract: HTTP status 404 expected, 200 received",
                "/status: 200 instead of 404"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_method_absent_from_a_path_answers_like_method_not_allowed() {
        let absent = |status, body| {
            check(exchange(
                "PUT",
                "/api/status",
                json!({}),
                json!(null),
                status,
                body,
            ))
        };
        assert_eq!(absent(405, json!({ "status": 405 })), [""; 0]);
        assert_eq!(
            absent(404, json!({ "status": 404 })),
            [
                "method absent from the contract for /api/status: HTTP status 405 expected, 404 received",
                "/status: 404 instead of 405"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn an_undeclared_status_is_a_deviation_and_its_body_is_not_checked() {
        let status = exchange(
            "GET",
            "/api/status",
            json!({}),
            json!(null),
            500,
            json!("anything"),
        );
        assert_eq!(
            check(status),
            ["HTTP status 500 not declared for GET /api/status"]
        );
    }

    #[tag(unit)]
    #[test]
    fn query_parameters_are_typed_by_their_schema_and_checked() {
        let items = |params| {
            check(exchange(
                "GET",
                "/api/items",
                params,
                json!(null),
                200,
                json!([]),
            ))
        };
        assert_eq!(
            items(json!({ "q": "7", "page": "-2", "ethereal": "true" })),
            [""; 0]
        );
        assert_eq!(items(json!({ "q": "x", "ethereal": "false" })), [""; 0]);
        let outside = "request outside the contract, but status 200: ";
        assert_eq!(
            items(json!({ "page": "2" })),
            [format!("{outside}required parameter missing: q")]
        );
        assert_eq!(
            items(json!({ "q": "x", "page": "abc", "ethereal": "maybe" })),
            [format!(
                "{outside}parameter page /: string instead of integer; parameter ethereal /: string instead of boolean"
            )]
        );
        assert_eq!(
            items(json!({ "q": "x", "size": "1" })),
            [format!("{outside}undeclared parameter: size")]
        );
    }

    #[tag(unit)]
    #[test]
    fn path_parameters_are_checked() {
        let folder = |path| {
            let mut deleted = exchange("DELETE", path, json!({}), json!(null), 204, json!(null));
            deleted["response"]["contentType"] = json!(null);
            check(deleted)
        };
        assert_eq!(folder("/api/folders/old"), [""; 0]);
        assert_eq!(
            folder("/api/folders/Old"),
            [
                r#"request outside the contract, but status 204: parameter name /: "Old" does not match ^[a-z]+$"#
            ]
        );
    }

    /// The server must refuse a request outside the contract: a 4xx answer is expected of it.
    #[tag(unit)]
    #[test]
    fn a_request_outside_the_contract_refused_with_a_4xx_status_complies() {
        let refused = exchange("GET", "/api/items", json!({}), json!(null), 400, json!({}));
        assert_eq!(check(refused), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn the_request_body_is_checked_against_its_schema() {
        let rename = |body: Value, status| {
            check(exchange(
                "PATCH",
                "/api/folders/old",
                json!({}),
                body,
                status,
                json!({}),
            ))
        };
        assert_eq!(
            rename(json!(r#"{"newName":"<SAVES_DIR>/Archive"}"#), 200),
            [""; 0]
        );
        let outside = "request outside the contract, but status 200: ";
        assert_eq!(
            rename(json!(null), 200),
            [format!("{outside}required request body missing")]
        );
        assert_eq!(
            rename(json!("{"), 200),
            [format!("{outside}request body: malformed JSON")]
        );
        assert_eq!(
            rename(json!(r#"{"other":1}"#), 200),
            [format!(
                "{outside}request body /other: no value is allowed here"
            )]
        );
        let rescan = exchange(
            "POST",
            "/api/rescan",
            json!({}),
            json!(null),
            200,
            json!({}),
        );
        assert_eq!(check(rescan), [""; 0]);
        let status = exchange(
            "GET",
            "/api/status",
            json!({}),
            json!("{}"),
            200,
            json!({ "scannedAt": 1 }),
        );
        assert_eq!(
            check(status),
            [format!("{outside}request body not expected")]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_content_type_must_be_declared() {
        let mut status = exchange(
            "GET",
            "/api/status",
            json!({}),
            json!(null),
            200,
            json!({ "scannedAt": 1 }),
        );
        status["response"]["contentType"] = json!("text/html");
        assert_eq!(
            check(status.clone()),
            [r#"Content-Type "text/html" not declared (expected: ["application/json"])"#]
        );
        status["response"]["contentType"] = json!(null);
        assert_eq!(
            check(status),
            [r#"Content-Type null not declared (expected: ["application/json"])"#]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_response_without_content_has_no_body_and_no_content_type() {
        let mut deleted = exchange(
            "DELETE",
            "/api/folders/old",
            json!({}),
            json!(null),
            204,
            json!(null),
        );
        deleted["response"]["contentType"] = json!(null);
        assert_eq!(check(deleted.clone()), [""; 0]);
        deleted["response"]["body"] = json!({});
        assert_eq!(check(deleted.clone()), ["response without body expected"]);
        deleted["response"]["body"] = json!(null);
        deleted["response"]["contentType"] = json!("application/json");
        assert_eq!(check(deleted), ["response without body expected"]);
    }

    /// The golden files replace the values that depend on the machine or the time by markers
    /// (`d2r_replay::normalise`): the schema applies to a plausible value of the real type instead.
    #[tag(unit)]
    #[test]
    fn markers_become_typed_values_of_their_field() {
        let typed = |field: &str, schema: Value| {
            let contract = Contract::parse(&YAML.replace(
                "scannedAt: { type: integer }",
                &format!("{field}: {schema}"),
            ))
            .unwrap();
            let body = json!({ "scannedAt": 1, field: format!("<{}>", if field == "durationMs" { "DURATION" } else { "TIMESTAMP" }) });
            contract
                .check(&exchange(
                    "GET",
                    "/api/status",
                    json!({}),
                    json!(null),
                    200,
                    body,
                ))
                .unwrap()
        };
        let integer = json!({ "type": "integer" });
        let date_time = json!({ "type": "string", "format": "date-time" });
        let revision = json!({ "type": "string", "pattern": "^[0-9a-f]{16}$" });
        assert_eq!(typed("scannedAt", integer.clone()), [""; 0]);
        assert_eq!(typed("durationMs", integer), [""; 0]);
        assert_eq!(typed("startedAt", date_time.clone()), [""; 0]);
        assert_eq!(typed("timestamp", date_time), [""; 0]);
        assert_eq!(typed("revision", revision.clone()), [""; 0]);
        assert_eq!(typed("fingerprint", revision), [""; 0]);
    }

    #[tag(unit)]
    #[test]
    fn the_saves_folder_marker_becomes_a_windows_path() {
        let body = json!({ "scannedAt": 1, "savesDir": "<SAVES_DIR>" });
        assert_eq!(
            check(exchange(
                "GET",
                "/api/status",
                json!({}),
                json!(null),
                200,
                body
            )),
            [""; 0]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_marker_on_a_field_that_is_not_normalized_is_a_deviation() {
        let body = json!({ "scannedAt": "<REVISION>", "other": ["<DURATION>", "text"] });
        assert_eq!(
            check(exchange(
                "GET",
                "/api/status",
                json!({}),
                json!(null),
                200,
                body
            )),
            ["/other/0: marker <DURATION> on a field that is not normalized"]
        );
        let body = json!({ "scannedAt": "late" });
        assert_eq!(
            check(exchange(
                "GET",
                "/api/status",
                json!({}),
                json!(null),
                200,
                body
            )),
            ["/scannedAt: string instead of integer"]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_defect_of_a_schema_is_an_error_of_the_contract() {
        let broken = |from: &str, to: &str, exchange: Value| {
            let contract = Contract::parse(&YAML.replace(from, to)).unwrap();
            contract.check(&exchange).unwrap_err().to_string()
        };
        let status = exchange(
            "GET",
            "/api/status",
            json!({}),
            json!(null),
            200,
            json!({ "scannedAt": 1 }),
        );
        assert_eq!(
            broken("required: [scannedAt]", "requried: [scannedAt]", status),
            "#/paths/~1status/get/responses/200/content/application~1json/schema/requried: unknown keyword"
        );
        let items = exchange(
            "GET",
            "/api/items",
            json!({ "q": "x" }),
            json!(null),
            200,
            json!({}),
        );
        assert_eq!(
            broken("schema: { type: string }", "schema: { typ: string }", items),
            "#/paths/~1items/get/parameters/0/schema/typ: unknown keyword"
        );
        let rename = exchange(
            "PATCH",
            "/api/folders/old",
            json!({}),
            json!(r#"{"x":1}"#),
            200,
            json!({}),
        );
        assert_eq!(
            broken(
                "additionalProperties: false",
                "additionalProperties: 1",
                rename
            ),
            "#/paths/~1folders~1{name}/patch/requestBody/content/application~1json/schema/additionalProperties: a schema is an object or a boolean"
        );
    }

    /// OpenAPI 3.1 is YAML 1.2: `y`, `n`, `on`, `off`, `yes` and `no` are strings, not booleans
    /// (`required: [..., x, y]` of `ItemRecord`).
    #[tag(unit)]
    #[test]
    fn plain_scalars_follow_yaml_1_2() {
        let contract = Contract::parse(&YAML.replace(
            "required: [scannedAt]",
            "required: [y, n, on, off, yes, no]",
        ))
        .unwrap();
        let body = json!({ "y": 1, "n": 1, "on": 1, "off": 1, "yes": 1, "no": 1 });
        let status = exchange("GET", "/api/status", json!({}), json!(null), 200, body);
        assert_eq!(contract.check(&status).unwrap(), [""; 0]);
    }
}
