# Second stage of the fixes (after fix.jq): rewrites that need to look up
# other component schemas.

.components.schemas as $S
| def name: sub("^#/components/schemas/"; "");
  def bare_union: (keys - ["type", "title", "description", "nullable"]) as $k | ($k == ["oneOf"] or $k == ["anyOf"]);
  # The members of a union, through references and nested unions; null when
  # the schema is not a union.
  def members:
    if has("$ref") then ($S[.["$ref"] | name] // {}) as $t
      | if ($t | bare_union) then [($t.oneOf // $t.anyOf)[] | (members // [.])[]] else null end
    elif bare_union then [(.oneOf // .anyOf)[] | (members // [.])[]]
    else null end;
  # Write-only properties of a schema, through allOf references.
  def write_only:
    if has("$ref") then ($S[.["$ref"] | name] // {}) | write_only
    else ([(.properties // {}) | to_entries[] | select(.value.writeOnly == true) | .key]
          + ([(.allOf // [])[] | write_only] | add // []))
    end;

  # 6. Cloudflare's base envelopes (api-response-common, -single,
  #    -collection) declare a placeholder "result" (object or string, array
  #    or object) that each operation's own schema narrows in an allOf. The
  #    generator intersects the two into a type nothing can fill. Drop the
  #    placeholder: the operation's own "result" is the one that counts.
  .components.schemas |= with_entries(
    if (.key | test("api-response-(common|single|collection)(-[0-9]+)?$"))
    then .value |= (
      (if (.properties.result? != null) then del(.properties.result) | (if (.required | type) == "array" then .required -= ["result"] else . end) else . end)
      | (if (.allOf | type) == "array" then .allOf |= map(if (.properties.result? != null) then del(.properties.result) else . end) else . end))
    else . end)

  # 7. allOf over a union (a DNS record is one of 21 record types, plus
  #    the fields every record has): a oneOf of allOfs, which the generator
  #    turns into one variant per member instead of an empty type. (anyOf
  #    would make it merge every member's fields into each variant.)
  | .components.schemas |= map_values(
      if (.allOf | type) == "array" then
        ([.allOf | to_entries[] | select(.value | members != null) | .key]) as $u
        | if ($u | length) == 1 then
            (.allOf[$u[0]] | members) as $m
            | ([.allOf | to_entries[] | select(.key != $u[0]) | .value]) as $rest
            | del(.allOf) + {oneOf: [$m[] | {allOf: ([.] + $rest)}]}
          else . end
      else . end)

  # 8. DNS records, as read. The response is "one of 21 record types" (each
  #    allOf the shared fields and its own) plus response-only fields. The
  #    generator cannot make a usable type of that (it merges fields across
  #    variants and requires them all), and a union keyed on "type" would
  #    reject any record type Cloudflare adds later. So the response record
  #    is one flat object: the shared and response-only fields, "type" and
  #    "content" as strings, the type-specific top-level fields (priority,
  #    private_routing), and "data" with every record type's data fields
  #    (CAA flags/tag/value, HTTPS and SVCB priority/target/value, ...), all
  #    optional. Requests keep the per-type union.
  | if ($S["dns-records_dns-record-response"] != null) then
      def own: if has("$ref") then ($S[.["$ref"] | name] // {}) else . end;
      ($S["dns-records_dns-record-response"]) as $resp
      | [$resp.allOf[] | members // empty | .[]] as $records
      | [$records[] | own | (.allOf // [])[] | own | select(has("properties") and (.properties | has("type"))) | .properties] as $own
      | ([$resp.allOf[] | select(members == null) | own | .properties // {}] | add // {}) as $rest
      | ($S["dns-records_dns-record-shared-fields"].properties // {}) as $shared
      # A field whose type differs between record types (flags: a number in
      # CAA and DNSKEY, a string in NAPTR) is left untyped.
      | ([$own[] | .data.properties? // {} | to_entries[]] | group_by(.key)
         | map({key: .[0].key, value: (if ([.[].value.type] | unique | length) > 1
                                       then {description: "Varies by record type."} else .[0].value end)})
         | from_entries) as $data
      | ([$own[] | del(.content, .type, .data)] | add // {}) as $extra
      | .components.schemas["dns-records_dns-record-response"] = {
          type: "object",
          description: "A DNS record, as returned by the API.",
          properties: ($shared + $extra + $rest + {
            type: {type: "string", description: "Record type (A, AAAA, CAA, HTTPS, SVCB, ...)."},
            content: {type: "string", description: "The record's content, formatted."},
            data: {type: "object", description: "Components of the record, for types that have them.", properties: $data}
          }),
          required: ["id", "name", "type"]
        }
      | .components.schemas["dns-records_comment"].nullable = true
    else . end

  # 1a, through references: write-only properties are never required.
  | .components.schemas |= map_values(
      if (.required | type) == "array" and (.allOf | type) == "array"
      then write_only as $w | .required |= map(select(IN($w[]) | not))
      else . end)

  # 9. A path parameter is never null: a parameter schema that is nullable
  #    (directly or through its reference) is used without "nullable", or the
  #    generated type cannot be written into the URL.
  | .components.schemas as $S2
  | walk(
      if type == "object" and .in? == "path" and (.schema? | type) == "object" then
        .schema |= (
          if has("$ref") then
            ($S2[.["$ref"] | sub("^#/components/schemas/"; "")] // null) as $t
            | if ($t != null and ($t.nullable // false)) then $t | del(.nullable) else . end
          else del(.nullable) end)
      else . end)

  # 10. Component names that differ only in case or separators
  #     (stream_liveInput and stream_live_input) become the same Rust type
  #     name: the later ones get a numeric suffix, and their references follow.
  | ([.components.schemas | keys[] | {k: ., n: (ascii_downcase | gsub("[^a-z0-9]"; ""))}]
     | group_by(.n) | map(select(length > 1) | .[1:] | to_entries[] | {(.value.k): "\(.value.k)_\(.key + 2)"}) | add // {}) as $rename
  | if ($rename | length) > 0 then
      .components.schemas |= with_entries(.key = ($rename[.key] // .key))
      | walk(if type == "object" and (.["$ref"]? | type) == "string" and (.["$ref"] | startswith("#/components/schemas/"))
             then (.["$ref"] | sub("^#/components/schemas/"; "")) as $n
                  | if $rename[$n] then .["$ref"] = "#/components/schemas/\($rename[$n])" else . end
             else . end)
    else . end
