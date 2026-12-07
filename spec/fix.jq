# Fixes applied to Cloudflare's openapi.json before generation, so that
# progenitor can take more of it. Each is generic (no operation is named) and
# keeps the meaning of the schema for a client.

def int_param:
  if type == "object" and .in? == "query"
     and (.name | IN("page", "per_page", "perPage", "page_size", "pageSize", "limit", "offset", "count", "per_page_count"))
     and (.schema?.type? == "number")
  then .schema.type = "integer" | .schema |= del(.format) else . end;

def scalar: type == "object" and (.type | IN("string", "number", "integer", "boolean"))
  and (has("properties") | not) and (has("$ref") | not) and (has("items") | not);

def error_code: (startswith("2") | not);

walk(
  if type == "object" then
    # 1. Cloudflare returns "messages": null and "errors": null on some
    #    endpoints (Workers custom domains, for one) although the schemas
    #    require arrays: make them optional, so null reads as None.
    (if (.properties? | type) == "object" and (.required? | type) == "array"
     then .required |= map(select(. != "messages" and . != "errors")) else . end)
    # 1a. A write-only property (a secret binding's text, a database
    #     password) is never in a response: not required, or responses fail.
    | (if (.properties? | type) == "object" and (.required? | type) == "array"
       then .properties as $p | .required |= map(select(($p[.].writeOnly // false) | not)) else . end)
    # 1b. New fields appear in responses before they appear in the spec: a
    #     client must not reject them (typify turns additionalProperties:
    #     false into deny_unknown_fields).
    | (if .additionalProperties? == false then del(.additionalProperties) else . end)
    # 2. "enum": [null] (a failure envelope's "result": null) cannot be
    #    combined with the success shape in an allOf: say only "nullable".
    | (if (.enum? | type) == "array" and (.enum | length) > 0 and (.enum | all(. == null))
       then del(.enum, .type) | .nullable = true else . end)
    # 3. A scalar written as anyOf/oneOf of scalars of one type (a TTL that is
    #    a number or the number 1; a KV value that is a string or a binary
    #    string): the scalar itself.
    | (if ((.anyOf // .oneOf) | type) == "array"
          and ((.anyOf // .oneOf) | length) > 0
          and ((.anyOf // .oneOf) | all(scalar))
          and ([(.anyOf // .oneOf)[].type | if . == "integer" then "number" else . end] | unique | length) == 1
       then .type = ([(.anyOf // .oneOf)[].type] | if all(. == "integer") then "integer" elif .[0] == "integer" then "number" else .[0] end)
            | del(.anyOf, .oneOf, .enum)
       else . end)
    # 4a. Enums of arrays or objects ("enum": [[]] for an always-empty
    #     messages list): no constraint, the plain type.
    | (if (.enum? | type) == "array" and (.enum | any(type == "array" or type == "object"))
       then del(.enum) else . end)
    # 4. String enums whose values collide as Rust names (count and COUNT,
    #    = and !=): a plain string.
    | (if (.enum? | type) == "array" and (.enum | all(type == "string"))
          and ([.enum[] | ascii_downcase | gsub("[^a-z0-9]"; "")] as $n
               | ($n | any(. == "")) or (($n | unique | length) < ($n | length)))
       then del(.enum) else . end)
  else . end
)
# 5. Operations: JSON where JSON is one of several request or success media
#    types; error responses whose schemas differ are left untyped (progenitor
#    takes one error type per operation).
| .paths |= map_values(with_entries(
    if (.key | IN("get", "put", "post", "delete", "patch", "head", "options")) then
      .value |= (
        (if (.requestBody?.content? | type) == "object" and (.requestBody.content | has("application/json"))
         then .requestBody.content |= {"application/json": .["application/json"]} else . end)
        | (if (.responses? | type) == "object" then
             .responses |= (
               # An error response written as allOf the success envelope and
               # the failure envelope ("success": true and false at once):
               # the failure envelope.
               with_entries(if (.key | error_code) and ((.value.content?["application/json"]?.schema?.allOf? | type) == "array")
                               and ([.value.content["application/json"].schema.allOf[] | select((.["$ref"]? // "") | test("failure"))] | length) == 1
                            then .value.content["application/json"].schema = ([.value.content["application/json"].schema.allOf[] | select((.["$ref"]? // "") | test("failure"))][0])
                            else . end)
               | with_entries(if (.key | startswith("2")) and ((.value.content? | type) == "object")
                               and (.value.content | has("application/json"))
                            then .value.content |= {"application/json": .["application/json"]} else . end)
               | ([to_entries[] | select(.key | error_code) | .value.content?] | unique | length) as $kinds
               | if $kinds > 1 then with_entries(if (.key | error_code) then .value |= del(.content) else . end) else . end)
           else . end))
    else . end))
# 6. Pagination parameters (page, per_page and the like) are counts:
#    integers, not the spec's "number", which the generated client would send
#    as page=1.0.
| .paths |= map_values(
    (if (.parameters? | type) == "array" then .parameters |= map(int_param) else . end)
    | with_entries(
        if (.key | IN("get", "put", "post", "delete", "patch", "head", "options"))
           and ((.value.parameters? | type) == "array")
        then .value.parameters |= map(int_param) else . end))
| (if (.components.parameters? | type) == "object" then .components.parameters |= map_values(int_param) else . end)
