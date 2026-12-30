# Streak API CLI Reference

Full command reference for `streak`.

## Commands

- [`streak agents`](#streak-agents)
- [`streak api-keys`](#streak-api-keys)
- [`streak boxes`](#streak-boxes)
- [`streak comments`](#streak-comments)
- [`streak contacts`](#streak-contacts)
- [`streak meetings`](#streak-meetings)
- [`streak organizations`](#streak-organizations)
- [`streak pipelines`](#streak-pipelines)
- [`streak pipelines fields`](#streak-pipelines-fields)
- [`streak pipelines stages`](#streak-pipelines-stages)
- [`streak search`](#streak-search)
- [`streak snippets`](#streak-snippets)
- [`streak tasks`](#streak-tasks)
- [`streak teams`](#streak-teams)
- [`streak users`](#streak-users)
- [`streak webhooks`](#streak-webhooks)

---

### `streak agents`

#### `streak agents get-agent-sessions`

Lists the agent's sessions a page at a time. Pass the returned nextCursor or previousCursor as cursor to get the next or previous page with the same direction and trigger kinds. A cursor can't be combined with start, direction, or triggerKinds.

`GET /v2/agents/{agentUserKey}/sessions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--agent-user-key` | `string` | Yes |  |
| `--direction` | `older | newer` | No | older lists newest first. newer lists oldest first. |
| `--start` | `integer (int64)` | No | Where the first page starts, in epoch milliseconds: sessions that started before it when paging older, at or after it when paging newer. Without it, paging older starts at the newest session and paging newer at the oldest. |
| `--trigger-kinds` | `string` | No | Lists sessions with at least one invocation matching any of the supplied trigger kinds. Pass a comma-separated list such as SCHEDULE,WEBHOOK or a JSON array such as ["SCHEDULE","WEBHOOK"]. |
| `--cursor` | `string` | No | Cursor returned by the previous response. Omit or leave empty to start from the beginning. |
| `--limit` | `integer (int32)` | No | Maximum number of results to return. Defaults to 100. Values above 500 are capped. |

#### `streak agents get-session`

Returns the session summary, changes, invocation inputs and transcript. Requires read access to the agent and every box referenced by its invocations.

`GET /v2/sessions/{sessionId}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--session-id` | `string` | Yes |  |

#### `streak agents get-team-agent-stats`

Returns each agent's assigned box count, session counts for the past seven days and latest session start across all time.

`GET /v2/teams/{teamKey}/agents/stats`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |

---

### `streak api-keys`

#### `streak api-keys create-api-key`

Create API key

`PUT /v1/apikeys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | No |  |

#### `streak api-keys delete-api-key`

Delete API key

`DELETE /v1/apikeys/{apiKeyKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--api-key-key` | `string` | Yes |  |

#### `streak api-keys get-api-keys`

List API keys

`GET /v1/apikeys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

---

### `streak boxes`

#### `streak boxes batch-delete-boxes`

Deletes the supplied boxes and their related records. Duplicate keys and missing boxes are ignored.

`POST /v2/pipelines/{pipelineKey}/boxes/batch/delete`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `streak boxes batch-get-boxes`

Returns boxes for the supplied keys. Missing or inaccessible boxes are omitted. All boxes must belong to the pipeline in the URL

`POST /v2/pipelines/{pipelineKey}/boxes/batch/get`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `streak boxes batch-update-boxes`

Updates the supplied boxes in a pipeline. Every box must exist and be editable by the current user.

`POST /v2/pipelines/{pipelineKey}/boxes/batch/update`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--override-validator` | `boolean` | No | Override blocking box validation rules when the current user has permission. |
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `streak boxes create-box`

Create a box

`POST /v2/pipelines/{pipelineKey}/boxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--override-validator` | `boolean` | No | Override blocking box validation rules when the current user has permission. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assigned-to` | `object[]` | No | Replaces the list of users in the box's Assigned To column. Identify each user by userKey or email. Send [] to clear all assignees. Omit to assign the creator on create or keep the current assignees on update. |
| `--contacts` | `object[]` | No | Contacts linked to the box. An empty list removes all contacts. |
| `--fields` | `object` | No | Custom field values keyed by field key. Null entries leave fields unchanged. |
| `--follower-keys` | `string[]` | No | Users following the box. An empty list removes all followers. |
| `--linked-box-keys` | `string[]` | No | Linked boxes. An empty list removes all links. |
| `--name` | `string` | Yes | Name of the new box. Must not be empty. |
| `--notes` | `string` | No | Box notes. An empty string clears the notes. |
| `--organizations` | `object[]` | No | Organizations linked to the box. An empty list removes all organizations. |
| `--stage-key` | `string` | No | Stage key in the pipeline. Omit to keep the current or default stage. |

#### `streak boxes delete-box`

Deletes a box and all of its contents. Leaves linked boxes, contacts and orgs untouched.

`DELETE /v1/boxes/{boxKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |

#### `streak boxes get-box`

Returns a box by key, including its custom fields, linked records and activity statistics.

`GET /v1/boxes/{boxKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |

#### `streak boxes get-box-field`

Returns one custom field value from a box. An unset value is omitted.

`GET /v1/boxes/{boxKey}/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--field-key` | `string` | Yes |  |

#### `streak boxes get-box-markdown`

Returns the box as one markdown document: an overview, its columns, contacts, organizations, linked boxes, tasks and pipeline, followed by its timeline. Email attachments and files in the timeline carry a download link when Streak can serve the file. Drive folders and forms never have one. A Drive link downloads Google Docs, Slides and Drawings as PDF and Google Sheets as XLSX, and returns HTTP 413 for a file larger than 25 MB. Anyone with a link can download the file without signing in, for 48 hours after this response. Every timestamp is ISO-8601 UTC. The document's structure is best-effort and may change; use the JSON endpoints for a stable contract.

`GET /v1/boxes/{boxKey}/md`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--max-tokens` | `integer (int32)` | No | A token cap for the entire document, counted with OpenAI's o200k_base encoding. It covers the box sections first, then uses the remaining tokens for the timeline. A marker shows where entries were left out. If the box does not fit under the cap, a 400 error shows the minimum it needs. Omit the cap to return the full box. |

#### `streak boxes get-recent-boxes`

Returns boxes recently viewed by the current user, most recently viewed first. Only accessible boxes are returned, so permission filtering may reduce the number of results. Limits above 20 are clamped to 20.

`GET /v2/boxes/recent`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer (int32)` | No | Number of items to return. Default: 5, Maximum: 20 |

#### `streak boxes get-timeline`

Returns activity visible to the current user. Items are newest first by default. Replies and attachments are grouped under their parent. Use nextPage alone to continue a page with the same filters and order.

`GET /v2/boxes/{boxKey}/timeline`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--direction` | `Descending | Ascending` | No | Chronological order: Descending (default) or Ascending, case insensitive. |
| `--filters` | `string` | No | JSON array of activity filters: CALL_LOGS, COMMENTS, FILES, EMAILS, HANGOUTS_CHAT, MEETING_NOTES, CALENDAR_EVENTS, NEWSFEED_BOX_CREATION_MOVE, NEWSFEED_BOX_EDIT, AGENT_RUNS. Omit for all supported activity; an empty array returns none. |
| `--next-page` | `string` | No | Opaque continuation token returned as nextPage. It preserves the original limit, direction, start, and filters. Send it without those other parameters. |
| `--limit` | `integer (int32)` | No | Number of items to return. Default: 100000 |

#### `streak boxes get-trending-boxes`

Returns accessible boxes viewed by teammates in the last seven days, ordered by the number of distinct viewers. The current user's views are excluded. Limits above 20 are clamped to 20.

`GET /v2/boxes/trending`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer (int32)` | No | Number of items to return. Default: 10, Maximum: 20 |

#### `streak boxes list-box-fields`

Returns the box's custom field values in pipeline field order. Unset values are omitted.

`GET /v1/boxes/{boxKey}/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |

#### `streak boxes list-boxes`

Returns boxes the current user can read in a pipeline. Omit limit to return all matching boxes. Pagination is applied before permission filtering.

`GET /v2/pipelines/{pipelineKey}/boxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--assigned-to-key` | `string` | No | Only return boxes assigned to this user. Assigned-only access always limits results to the current user. |
| `--sort-by` | `string` | No | Sort order; defaults to creationTimestamp. |
| `--stage-key` | `string` | No | Only return boxes in this stage. |
| `--limit` | `integer (int32)` | No | Number of items to return. Maximum: 1000 |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak boxes list-contact-boxes`

Returns accessible boxes linked to a contact. Pass the returned cursor to continue. hasNextPage indicates whether a continuation cursor is available, even if permission filtering leaves the results empty.

`GET /v2/contacts/{contactKey}/boxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--contact-key` | `string` | Yes |  |
| `--cursor` | `string` | No | Cursor returned by the previous response. Omit or leave empty to start from the beginning. |

#### `streak boxes list-organization-boxes`

Returns accessible boxes linked to an organization. Pass the returned cursor to continue. hasNextPage indicates whether a continuation cursor is available, even if permission filtering leaves the results empty.

`GET /v2/organizations/{organizationKey}/boxes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--organization-key` | `string` | Yes |  |
| `--cursor` | `string` | No | Cursor returned by the previous response. Omit or leave empty to start from the beginning. |

#### `streak boxes update-box`

Applies the supplied properties to a box. Omitted or null properties leave values unchanged.

`POST /v1/boxes/{boxKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--override-validator` | `boolean` | No | Override blocking box validation rules when the current user has permission. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assigned-to` | `object[]` | No | Replaces the list of users in the box's Assigned To column. Identify each user by userKey or email. Send [] to clear all assignees. Omit to assign the creator on create or keep the current assignees on update. |
| `--contacts` | `object[]` | No | Contacts linked to the box. An empty list removes all contacts. |
| `--fields` | `object` | No | Custom field values keyed by field key. Null entries leave fields unchanged. |
| `--follower-keys` | `string[]` | No | Users following the box. An empty list removes all followers. |
| `--linked-box-keys` | `string[]` | No | Linked boxes. An empty list removes all links. |
| `--name` | `string` | No | Box name. Empty or omitted values leave the name unchanged. |
| `--notes` | `string` | No | Box notes. An empty string clears the notes. |
| `--organizations` | `object[]` | No | Organizations linked to the box. An empty list removes all organizations. |
| `--pipeline-key` | `string` | No | Destination pipeline key when moving a box. |
| `--stage-key` | `string` | No | Stage key in the pipeline. Omit to keep the current or default stage. |

#### `streak boxes update-field`

Sets a custom field value. Omit value or send null to clear the field.

`POST /v1/boxes/{boxKey}/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--field-key` | `string` | Yes |  |
| `--override-validator` | `boolean` | No | Override blocking box validation rules when the current user has permission. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--value` | `string` | No | Field value. Omit or use null to clear the field. |

#### `streak boxes update-fields`

Sets the supplied custom fields. Null or omitted values clear fields. Date values in this legacy response are epoch-millisecond strings.

`POST /v1/boxes/{boxKey}/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--override-validator` | `boolean` | No | Override blocking box validation rules when the current user has permission. |
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

---

### `streak comments`

#### `streak comments create-comment`

Create comment

`POST /v2/boxes/{boxKey}/comments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--disable-notifications` | `boolean` | No | When true, disables notifications to following and assigned users of the box, only users explicitly @mentioned in this comment are notified. |
| `--mentions` | `object[]` | No | Mention ranges in the comment text. |
| `--message` | `string` | Yes | Comment text. |
| `--parent` | `string` | No | Parent comment key when creating a reply. |
| `--search-for-at-mentions` | `boolean` | No | Whether to scan the comment text for unstructured @mentions of users display name, first name or email address. |

#### `streak comments delete-comment`

Delete comment

`DELETE /v2/comments/{commentKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--comment-key` | `string` | Yes |  |

#### `streak comments get-comment`

Get comment

`GET /v2/comments/{commentKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--comment-key` | `string` | Yes |  |

#### `streak comments get-comments`

List comments

`GET /v2/boxes/{boxKey}/comments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |

#### `streak comments react-to-comment`

React to comment

`POST /v2/comments/{commentKey}/react`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--comment-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--emoji` | `string` | Yes | Emoji to add or remove as a reaction. |

#### `streak comments unreact-to-comment`

Remove comment reaction

`POST /v2/comments/{commentKey}/unreact`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--comment-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--emoji` | `string` | Yes | Emoji to add or remove as a reaction. |

#### `streak comments update-comment`

Update comment

`POST /v2/comments/{commentKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--comment-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--mentions` | `object[]` | No | New mention ranges for the comment text. Omit this field to keep existing mentions unchanged. |
| `--message` | `string` | No | New comment text. Omit this field to keep the existing comment text unchanged. |

---

### `streak contacts`

#### `streak contacts create-contact`

Creates a contact from its basic details. Links and custom fields require a subsequent update.

`POST /v2/teams/{teamKey}/contacts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes | Key of the team. |
| `--get-if-existing` | `boolean` | No | Return an existing email match instead of creating a contact. When getIfExisting=true, an email match is returned without merging new values. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--addresses` | `string[]` | No | Postal addresses for the contact. |
| `--domains` | `string[]` | No | Website domains associated with the contact. |
| `--email-addresses` | `string[]` | No | Email addresses for the contact. |
| `--facebook-handle` | `string` | No | Facebook handle. |
| `--family-name` | `string` | No | Family name. |
| `--given-name` | `string` | No | Given name. |
| `--instagram-handle` | `string` | No | Instagram handle. |
| `--linkedin-handle` | `string` | No | LinkedIn handle. |
| `--other` | `string` | No | Additional notes about the contact. |
| `--phone-numbers` | `string[]` | No | Phone numbers for the contact. |
| `--photo-url` | `string` | No | URL for the contact's photo. |
| `--title` | `string` | No | Job title. |
| `--twitter-handle` | `string` | No | Twitter handle. |

#### `streak contacts create-contact-field`

Creates a custom contact field for a team and assigns its field key.

`POST /v2/teams/{teamKey}/contacts/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-value` | `string` | No | Default text for the field. Omit to leave the field without a default. |
| `--dropdown-settings` | `object` | No | Complete dropdown option list, when applicable. |
| `--dropdown-settings.items` | `object[]` | No | Dropdown options in display order. |
| `--name` | `string` | Yes | Display name for the field. Leading and trailing spaces are removed. |
| `--tag-settings` | `object` | No | Complete tag list, when applicable. |
| `--tag-settings.tags` | `object[]` | No | Tags in display order. |
| `--type` | `TEXT_INPUT | DROPDOWN | CHECKBOX | DATE | PERSON | FORMULA | TAG | TEAM_CONTACT | TEAM_ORGANIZATION` | Yes | Data type stored by the field. |

#### `streak contacts delete-contact`

Deletes a contact and schedules cleanup of its links. A missing contact returns 404.

`DELETE /v2/contacts/{contactKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--contact-key` | `string` | Yes | Key of the contact. |

#### `streak contacts delete-contact-field`

Deletes a custom contact field definition and schedules its stored values for removal.

`DELETE /v2/teams/{teamKey}/contacts/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |

#### `streak contacts get-contact`

Get contact

`GET /v2/contacts/{contactKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--contact-key` | `string` | Yes | Key of the contact. |

#### `streak contacts get-contact-field`

Get contact field

`GET /v2/teams/{teamKey}/contacts/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |

#### `streak contacts get-contacts`

Returns accessible contacts indexed by their requested keys. Missing and inaccessible contacts are omitted.

`POST /v2/contacts/batch/get`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `streak contacts list-contact-fields`

Returns the team's custom contact field definitions, indexed by field key.

`GET /v2/teams/{teamKey}/contacts/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |

#### `streak contacts list-contacts`

Lists contacts in stable order. Pass the returned cursor to continue; keep the same after filter across pages. A full last page may be followed by an empty page.

`GET /v2/teams/{teamKey}/contacts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes | Key of the team. |
| `--after` | `integer (int64)` | No | Include contacts last saved at or after this epoch-seconds timestamp. |
| `--cursor` | `string` | No | Cursor returned by the previous response. Omit or leave empty to start from the beginning. |
| `--limit` | `integer (int32)` | No | Maximum number of results to return. Defaults to 100. Values above 1000 are capped. |

#### `streak contacts update-contact`

Applies supplied changes. Null or omitted fields remain unchanged.

`POST /v2/contacts/{contactKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--contact-key` | `string` | Yes | Key of the contact. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--addresses` | `string[]` | No | Replacement postal addresses. Empty entries are removed. |
| `--contact-links` | `object[]` | No | Replacement links to contacts; an empty list removes the links. |
| `--domains` | `string[]` | No | Replacement website domains. |
| `--email-addresses` | `string[]` | No | Replacement email addresses; a contact must retain an email address or a name. |
| `--facebook-handle` | `string` | No | Replacement Facebook handle. |
| `--family-name` | `string` | No | New family name; an empty string clears it if another identifier remains. |
| `--fields` | `object` | No | Custom-field values to merge by field key. Null entries are ignored; an empty map leaves existing fields unchanged. |
| `--given-name` | `string` | No | New given name; an empty string clears it if another identifier remains. |
| `--instagram-handle` | `string` | No | Replacement Instagram handle. |
| `--linkedin-handle` | `string` | No | Replacement LinkedIn handle. |
| `--org-links` | `object[]` | No | Replacement links to organizations; an empty list removes the links. |
| `--other` | `string` | No | New notes; an empty string clears them. |
| `--phone-numbers` | `string[]` | No | Replacement phone numbers. Empty entries are removed. |
| `--photo-url` | `string` | No | Replacement photo URL. |
| `--title` | `string` | No | New job title; an empty string clears it. |
| `--twitter-handle` | `string` | No | Replacement Twitter handle. |

#### `streak contacts update-contact-field`

Replaces a custom contact field definition. Omitted optional properties are cleared.

`POST /v2/teams/{teamKey}/contacts/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-value` | `string` | No | Default text for the field. Omit to leave the field without a default. |
| `--dropdown-settings` | `object` | No | Complete dropdown option list, when applicable. |
| `--dropdown-settings.items` | `object[]` | No | Dropdown options in display order. |
| `--name` | `string` | Yes | Display name for the field. Leading and trailing spaces are removed. |
| `--tag-settings` | `object` | No | Complete tag list, when applicable. |
| `--tag-settings.tags` | `object[]` | No | Tags in display order. |
| `--type` | `TEXT_INPUT | DROPDOWN | CHECKBOX | DATE | PERSON | FORMULA | TAG | TEAM_CONTACT | TEAM_ORGANIZATION` | Yes | Data type stored by the field. |

#### `streak contacts update-contact-field-value`

Sets one custom text field value on a contact. An empty string clears its text.

`POST /v2/teams/{teamKey}/contacts/{contactKey}/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--contact-key` | `string` | Yes |  |
| `--field-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--value` | `string` | Yes | Text to store. Use an empty string to clear the text. |

---

### `streak meetings`

#### `streak meetings create-meeting`

Create meeting

`POST /v2/boxes/{boxKey}/meetings`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--duration` | `integer (int64)` | No | Meeting duration in milliseconds. |
| `--is-draft` | `boolean` | No | Whether this meeting is a draft. |
| `--meeting-type` | `CALL_LOG | MEETING_NOTES` | Yes | Meeting type. |
| `--notes` | `string` | No | Meeting notes. |
| `--start-timestamp` | `integer (int64)` | Yes | Meeting start timestamp, in epoch milliseconds. |
| `--task-keys` | `string[]` | No | Task keys associated with this meeting. |

#### `streak meetings delete-meeting`

Delete meeting

`DELETE /v2/meetings/{meetingKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--meeting-key` | `string` | Yes |  |

#### `streak meetings get-meeting`

Get meeting

`GET /v2/meetings/{meetingKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--meeting-key` | `string` | Yes |  |

#### `streak meetings get-meetings`

List meetings

`GET /v2/boxes/{boxKey}/meetings`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes |  |
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak meetings update-meeting`

Update meeting

`POST /v2/meetings/{meetingKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--meeting-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--duration` | `integer (int64)` | No | New meeting duration in milliseconds. Omit this field to keep the existing duration unchanged. |
| `--is-draft` | `boolean` | No | Whether to publish a draft meeting. Omit this field to keep the existing draft state unchanged. |
| `--meeting-type` | `string` | No | New meeting type. Omit this field to keep the existing meeting type unchanged. |
| `--notes` | `string` | No | New meeting notes. Omit this field to keep the existing notes unchanged. |
| `--start-timestamp` | `integer (int64)` | No | New meeting start timestamp, in epoch milliseconds. Omit this field to keep the existing start time unchanged. |
| `--task-keys` | `string[]` | No | Replacement task keys associated with this meeting. Omit this field to keep existing task keys unchanged. |

---

### `streak organizations`

#### `streak organizations create-organization`

Creates an organization in a team. Available enrichment data may fill missing details. Provide a name or at least one domain. Set custom fields and relationships in a subsequent update.

`POST /v2/teams/{teamKey}/organizations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes | Key of the team. |
| `--get-if-existing` | `boolean` | No | Return an existing organization matching a supplied domain instead of creating another organization. The supplied values are not merged into the existing organization. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--addresses` | `string[]` | No | Postal addresses for the organization. |
| `--domains` | `string[]` | No | Website domains for the organization, with the primary domain first. |
| `--employee-count` | `string` | No | Company size as text, which can include an employee-count range. |
| `--facebook-handle` | `string` | No | Facebook profile handle or URL. |
| `--industry` | `string` | No | Industry of the organization. |
| `--instagram-handle` | `string` | No | Instagram profile handle or URL. |
| `--linkedin-handle` | `string` | No | LinkedIn profile handle or URL. |
| `--logo-u-r-l` | `string` | No | URL of the organization's logo. |
| `--name` | `string` | No | Organization name. |
| `--other` | `string` | No | Freeform notes about the organization. |
| `--phone-numbers` | `string[]` | No | Phone numbers for the organization. |
| `--twitter-handle` | `string` | No | Twitter profile handle or URL. |

#### `streak organizations create-organization-field`

Creates a custom organization field for a team and assigns its field key.

`POST /v2/teams/{teamKey}/organizations/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-value` | `string` | No | Default text for the field. Omit to leave the field without a default. |
| `--dropdown-settings` | `object` | No | Complete dropdown option list, when applicable. |
| `--dropdown-settings.items` | `object[]` | No | Dropdown options in display order. |
| `--name` | `string` | Yes | Display name for the field. Leading and trailing spaces are removed. |
| `--tag-settings` | `object` | No | Complete tag list, when applicable. |
| `--tag-settings.tags` | `object[]` | No | Tags in display order. |
| `--type` | `TEXT_INPUT | DROPDOWN | CHECKBOX | DATE | PERSON | FORMULA | TAG | TEAM_CONTACT | TEAM_ORGANIZATION` | Yes | Data type stored by the field. |

#### `streak organizations delete-organization`

Deletes an organization and schedules removal of its relationships and box links.

`DELETE /v2/organizations/{organizationKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--organization-key` | `string` | Yes | Key of the organization. |

#### `streak organizations delete-organization-field`

Deletes a custom organization field definition and schedules its stored values for removal.

`DELETE /v2/teams/{teamKey}/organizations/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |

#### `streak organizations get-organization`

Returns an organization accessible to the current user, including custom fields and relationships.

`GET /v2/organizations/{organizationKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--organization-key` | `string` | Yes | Key of the organization. |

#### `streak organizations get-organization-field`

Get organization field

`GET /v2/teams/{teamKey}/organizations/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |

#### `streak organizations get-organizations`

Returns organizations keyed by their organization keys. Missing and inaccessible organizations are omitted.

`POST /v2/organizations/batch/get`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | Yes | Request body as JSON (or `-` to read from stdin) |

#### `streak organizations list-organization-fields`

Returns the team's custom organization field definitions, indexed by field key.

`GET /v2/teams/{teamKey}/organizations/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |

#### `streak organizations list-organizations`

Returns organizations in a team, ordered by key. Pass the returned cursor to retrieve the next page.

`GET /v2/teams/{teamKey}/organizations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes | Key of the team. |
| `--cursor` | `string` | No | Cursor returned by the previous response. Omit or leave empty to start from the beginning. |
| `--limit` | `integer (int32)` | No | Maximum number of results to return. Defaults to 100. Values above 1000 are capped. |

#### `streak organizations update-organization`

Updates an organization. Omitted and null properties are unchanged. Supplied lists replace existing lists, subject to field validation.

`POST /v2/organizations/{organizationKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--organization-key` | `string` | Yes | Key of the organization. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--addresses` | `string[]` | No | Replacement postal addresses. An empty list clears existing addresses. |
| `--contact-links` | `object[]` | No | Replacement contact relationships. An empty list removes existing relationships. |
| `--domains` | `string[]` | No | Replacement domains, with the primary domain first. An empty list clears domains if a name remains. |
| `--employee-count` | `string` | No | Replacement company size as text, including employee-count ranges. |
| `--facebook-handle` | `string` | No | Replacement Facebook profile handle or URL. |
| `--fields` | `object` | No | Custom field values to change, keyed by field ID. Omitted keys and null values are unchanged; an empty object makes no changes. |
| `--industry` | `string` | No | Replacement industry. |
| `--instagram-handle` | `string` | No | Replacement Instagram profile handle or URL. |
| `--linkedin-handle` | `string` | No | Replacement LinkedIn profile handle or URL. |
| `--logo-u-r-l` | `string` | No | Replacement organization logo URL. |
| `--name` | `string` | No | Replacement organization name. A name or domain must remain after the update. |
| `--org-links` | `object[]` | No | Replacement organization relationships. An empty list removes existing relationships. |
| `--other` | `string` | No | Replacement notes. An empty string clears the notes. |
| `--phone-numbers` | `string[]` | No | Replacement phone numbers. An empty list clears existing phone numbers. |
| `--twitter-handle` | `string` | No | Replacement Twitter profile handle or URL. |

#### `streak organizations update-organization-field`

Replaces a custom organization field definition. Omitted optional properties are cleared.

`POST /v2/teams/{teamKey}/organizations/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-value` | `string` | No | Default text for the field. Omit to leave the field without a default. |
| `--dropdown-settings` | `object` | No | Complete dropdown option list, when applicable. |
| `--dropdown-settings.items` | `object[]` | No | Dropdown options in display order. |
| `--name` | `string` | Yes | Display name for the field. Leading and trailing spaces are removed. |
| `--tag-settings` | `object` | No | Complete tag list, when applicable. |
| `--tag-settings.tags` | `object[]` | No | Tags in display order. |
| `--type` | `TEXT_INPUT | DROPDOWN | CHECKBOX | DATE | PERSON | FORMULA | TAG | TEAM_CONTACT | TEAM_ORGANIZATION` | Yes | Data type stored by the field. |

#### `streak organizations update-organization-field-value`

Sets one custom text field value on an organization. An empty string clears its text.

`POST /v2/teams/{teamKey}/organizations/{organizationKey}/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--organization-key` | `string` | Yes |  |
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--value` | `string` | Yes | Text to store. Use an empty string to clear the text. |

---

### `streak pipelines`

#### `streak pipelines create-pipeline`

Create pipeline

`POST /v2/pipelines`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-permission-set-name` | `string` | No | Default permission set for users without an explicit assignment. |
| `--description` | `string` | No | Pipeline description. |
| `--fields` | `object[]` | No | Fields to create in the pipeline. |
| `--icon` | `string` | No | Pipeline icon name. |
| `--name` | `string` | Yes | Pipeline name. |
| `--sharing-restricted-to-team` | `boolean` | No | Whether sharing is restricted to members of the owning team. |
| `--stages` | `string[]` | Yes | Stage names in display order. |
| `--team-key` | `string` | Yes | Key for the team that will own the pipeline. |
| `--template-type` | `string` | No | Template identifier associated with the pipeline. |

#### `streak pipelines delete-pipeline`

Delete pipeline

`DELETE /v2/pipelines/{pipelineKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |

#### `streak pipelines get-pipeline`

Get pipeline

`GET /v2/pipelines/{pipelineKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |

#### `streak pipelines list-pipelines`

List pipelines

`GET /v2/pipelines`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sort-by` | `string` | No |  |
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak pipelines update-pipeline`

Updates the supplied Pipeline fields. Omitted fields remain unchanged.

`POST /v2/pipelines/{pipelineKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--acl-entries` | `object[]` | No | Replacement sharing entries. Omit to keep existing sharing; an empty list is invalid. |
| `--custom-permission-sets` | `object` | No | Replacement custom permission sets. Omit to keep existing sets. |
| `--default-permission-set-name` | `string` | No | New default permission set. Omit to keep the current value. |
| `--description` | `string` | No | New description. Omit to keep the current description. |
| `--icon` | `string` | No | New icon. Omit to keep the current icon. |
| `--name` | `string` | No | New name. Omit to keep the current name. |
| `--sharing-restricted-to-team` | `boolean` | No | New team sharing restriction. Omit to keep the current value. |
| `--stage-color-theme` | `string` | No | New stage color theme. Omit to keep the current theme. |
| `--stage-order` | `string[]` | No | Complete stage order. Omit to keep the current order; an empty list is invalid. |
| `--team-key` | `string` | No | New team key. Omit to keep the current team. |

---

### `streak pipelines fields`

#### `streak pipelines fields create`

Create pipeline field

`POST /v2/pipelines/{pipelineKey}/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-value` | `string` | No | Initial default value. Currently only used for formula fields. |
| `--name` | `string` | Yes | Field name. |
| `--type` | `TEXT_INPUT | DROPDOWN | CHECKBOX | DATE | PERSON | FORMULA | TAG | TEAM_CONTACT | TEAM_ORGANIZATION` | Yes | Field data type. |

#### `streak pipelines fields delete`

Deletes a custom field and clears the value from all the pipeline's boxes.

`DELETE /v1/pipelines/{pipelineKey}/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--pipeline-key` | `string` | Yes |  |

#### `streak pipelines fields get`

Get pipeline field

`GET /v1/pipelines/{pipelineKey}/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--pipeline-key` | `string` | Yes |  |

#### `streak pipelines fields list`

List pipeline fields

`GET /v1/pipelines/{pipelineKey}/fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |

#### `streak pipelines fields update`

Updates a field's name, default value, options, or AI settings.

`POST /v1/pipelines/{pipelineKey}/fields/{fieldKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--field-key` | `string` | Yes |  |
| `--pipeline-key` | `string` | Yes |  |
| `--add-only` | `boolean` | No | Append dropdown or tag options while retaining existing options. Defaults to false. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--ai-settings` | `object` | No | AI settings to update. |
| `--ai-settings.prompt` | `string` | No | AI prompt. An empty string clears it. |
| `--ai-settings.source` | `string` | No | Content used for AI autofill. |
| `--default-value` | `string` | No | New default value or formula. |
| `--dropdown-settings` | `object` | No | Dropdown options to apply. |
| `--dropdown-settings.items` | `object[]` | No | Options to keep or add. An empty list removes all options unless addOnly is true. |
| `--name` | `string` | No | New field name. |
| `--tag-settings` | `object` | No | Tag options to apply. |
| `--tag-settings.tags` | `object[]` | No | Tags to keep or add. An empty list removes all tags unless addOnly is true. |

---

### `streak pipelines stages`

#### `streak pipelines stages create`

Creates a stage at the end of the pipeline's stage order.

`POST /v2/pipelines/{pipelineKey}/stages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--color` | `object` | No | Custom stage colors. Omit or set to null to use the pipeline theme. |
| `--color.background-color` | `string` | No | Background color as a CSS color string. |
| `--color.foreground-color` | `string` | No | Foreground color as a CSS color string. |
| `--name` | `string` | Yes | Nonempty name of the new stage. |

#### `streak pipelines stages delete`

Deletes an empty stage. The final stage in a pipeline cannot be deleted.

`DELETE /v2/pipelines/{pipelineKey}/stages/{stageKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--stage-key` | `string` | Yes |  |

#### `streak pipelines stages get`

Get stage

`GET /v2/pipelines/{pipelineKey}/stages/{stageKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--stage-key` | `string` | Yes |  |

#### `streak pipelines stages list`

List stages

`GET /v2/pipelines/{pipelineKey}/stages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |

#### `streak pipelines stages update`

Update stage

`POST /v2/pipelines/{pipelineKey}/stages/{stageKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--stage-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--color` | `object` | No | Custom stage colors. Set both foregroundColor and backgroundColor to empty strings to reset to the pipeline theme. |
| `--color.background-color` | `string` | No | Background color as a CSS color string. |
| `--color.foreground-color` | `string` | No | Foreground color as a CSS color string. |
| `--name` | `string` | No | Nonempty new stage name. |

---

### `streak search`

#### `streak search search`

Searches visible boxes, contacts, and organizations by query, or visible boxes by exact name. Exactly one of query or name must be provided.

`GET /v1/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--name` | `string` | No | Exact box name to search for. |
| `--page` | `integer (int32)` | No | Zero-based page number. |
| `--pipeline-key` | `string[]` | No | Pipeline keys to constrain the search to. |
| `--query` | `string` | No | Full-text query to search across boxes, contacts, and organizations. |
| `--stage-key` | `string[]` | No | Stage keys to constrain the search to. |
| `--team-key` | `string[]` | No | Team keys to constrain the search to. |

---

### `streak snippets`

#### `streak snippets create-snippet`

Saves a reusable email template for Gmail, such as a follow-up or introduction. Give it a name so the user can find it, and optionally a shortcut to insert it while composing. The subject and body can contain variables for personalization. Omit pipelineKey for a personal snippet or supply it to share with that pipeline. Each call creates a separate template and sends no email.

`POST /v2/snippets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--pipeline-key` | `string` | No | Pipeline to share the snippet with; omit to create a personal snippet. |
| `--snippet-key-shortcut` | `string` | No | Shortcut to type in Gmail to insert this template. Cannot start with + or @. |
| `--snippet-name` | `string` | Yes | Snippet name; must be nonblank and at most 499 characters. |
| `--snippet-text` | `string` | No | Template body. Use {{contact_givenName\|there}} to greet a recipient by first name, falling back to 'there'. |
| `--snippet-type` | `string` | No | Use TEXT for plain text or HTML for markup. Defaults to HTML. |
| `--subject` | `string` | No | Optional email subject. |

#### `streak snippets delete-snippet`

Deletes a saved email template the user can edit. Deleting a shared snippet removes it for everyone who uses it in that pipeline. To keep the template for personal use, change its sharing instead. Deleting a snippet leaves previously sent emails intact.

`DELETE /v2/snippets/{snippetKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--snippet-key` | `string` | Yes | Key of the saved template to delete. |

#### `streak snippets get-snippet`

Reads a saved Gmail template. Use template.bodyText to read the message, template.bodyHtml for a formatted draft and snippetText to edit the saved body in its original format. Check template.variables for placeholders to fill when drafting. For example, in 'Hi {{contact_givenName|there}}', use the contact's first name if known or 'there' otherwise. Reading a snippet leaves the placeholders intact and sends no email.

`GET /v2/snippets/{snippetKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--snippet-key` | `string` | Yes |  |

#### `streak snippets list-pipeline-snippets`

Lists the reusable email templates shared with one pipeline, newest first. Use this to find a team's standard replies, such as a sales follow-up or a candidate invitation. Personal snippets and templates from other pipelines are excluded. Results include the original email body. Use limit to keep responses small. Start at page 0 and increment page with the same limit while hasNextPage is true. Omitting limit returns every match.

`GET /v2/pipelines/{pipelineKey}/snippets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes | Key of the pipeline whose shared templates to list. |
| `--include-template` | `boolean` | No | Include the template for each snippet by default. Set to false for a smaller response that still includes the original subject and snippetText. |
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak snippets list-snippets`

Finds reusable Gmail templates in the user's personal snippets and pipelines they can access. Search by name, shortcut or a phrase from the email. Name and shortcut matches come first, then subject matches, then body matches. Use the returned key to read, edit or delete a snippet. Use limit to keep responses small. Start at page 0 and increment page with the same limit while hasNextPage is true. Omitting limit returns every match.

`GET /v2/snippets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--include-template` | `boolean` | No | Include the template for each snippet by default. Set to false for a smaller response that still includes the original subject and snippetText. |
| `--query` | `string` | No | Case-insensitive text to find in names, shortcuts, subjects or visible email text. Omit to list snippets newest first. |
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak snippets update-snippet`

Edits a saved Gmail template for future use. Changes to a shared snippet affect everyone using it in the pipeline. Omitted or null fields keep their values. To edit the body, read the snippet first and replace snippetText in its existing format. To share it, set partOfPipeline to true and supply pipelineKey. To make it personal, set partOfPipeline to false and omit pipelineKey. Changing sharing can change the snippet key. Use the key in the response for subsequent calls.

`POST /v2/snippets/{snippetKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--snippet-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--part-of-pipeline` | `boolean` | No | False makes a shared snippet personal and requires pipelineKey to be omitted or null. True requires pipelineKey. |
| `--pipeline-key` | `string` | No | Destination pipeline. Sharing a personal snippet also requires partOfPipeline to be true. |
| `--snippet-key-shortcut` | `string` | No | New Gmail shortcut. Cannot start with + or @. An empty string removes it. |
| `--snippet-name` | `string` | No | New name; must be nonblank and at most 499 characters. |
| `--snippet-text` | `string` | No | Entire replacement body in the existing snippetType format. An empty string clears it. |
| `--subject` | `string` | No | New email subject; an empty string clears the subject. |

---

### `streak tasks`

#### `streak tasks create-task`

Create task

`POST /v2/boxes/{boxKey}/tasks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes | Key for the box to create the task on. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assigned-to` | `object[]` | No | Users to assign to this task, each identified by userKey or email. Omit to assign the creator. Send [] to create an unassigned task. |
| `--draft` | `boolean` | No |  |
| `--due-date` | `integer (int64)` | No | Task due date, in epoch milliseconds. Use -1 to create a task with no due date. |
| `--is-draft` | `boolean` | No | Whether to create this task as a draft. Draft tasks do not send notifications or webhooks. |
| `--meeting-key` | `string` | No | Key for the meeting this task belongs to, when any. |
| `--team-contact-key` | `string` | No | Key for the contact used to infer suggested task actions. |
| `--text` | `string` | Yes | Task text. |

#### `streak tasks delete-task`

Delete task

`DELETE /v2/tasks/{taskKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--task-key` | `string` | Yes | Key for the task to delete. |

#### `streak tasks get-assigned-tasks`

Lists tasks across all pipelines and boxes. By default, returns incomplete tasks assigned to the current user before tomorrow in the user's timezone, which includes today's and overdue tasks. Use userKeys, pipelineKey, includeCompleted, direction, limit, and sortOrder to page through other agenda slices.

`GET /v2/tasks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--direction` | `string` | No | Agenda direction. Accepted values are desc, past, asc, and future. Defaults to desc. |
| `--include-completed` | `boolean` | No | Whether completed tasks should be included in the returned agenda. |
| `--limit` | `integer (int32)` | No | Maximum number of tasks to return per assigned user. |
| `--pipeline-key` | `string` | No | Key for the pipeline to filter tasks to. Omit to search across all visible pipelines. |
| `--sort-order` | `string` | No | Opaque 30-digit sort cursor returned as task.sortOrder. Omit to use tomorrow at local midnight as the cursor boundary. |
| `--user-keys` | `string[]` | No | User keys whose assigned tasks should be returned. Omit to return tasks assigned to the current user. |

#### `streak tasks get-task`

Get task

`GET /v2/tasks/{taskKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--task-key` | `string` | Yes | Key for the task to return. |

#### `streak tasks get-tasks-for-box`

List box tasks

`GET /v2/boxes/{boxKey}/tasks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--box-key` | `string` | Yes | Key for the box whose tasks should be listed. |
| `--limit` | `integer (int32)` | No | Number of items to return. Maximum: 1000 |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak tasks update-task`

Updates a task by key. Omitted body fields are left unchanged.

`POST /v2/tasks/{taskKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--task-key` | `string` | Yes | Key for the task to update. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assigned-to` | `object[]` | No | Replaces all task assignees. Identify each user by userKey or email. Send [] to remove all assignees. Omit to keep current assignees. |
| `--draft` | `boolean` | No |  |
| `--due-date` | `integer (int64)` | No | New task due date, in epoch milliseconds. Use -1 to clear the due date. |
| `--is-draft` | `boolean` | No | Whether to publish a draft task. Omit this field to keep existing draft state unchanged. |
| `--meeting-key` | `string` | No | Key for the meeting this task belongs to. Omit this field to keep existing meeting unchanged. |
| `--status` | `string` | No | New task completion status. Omit this field to keep existing status unchanged. |
| `--text` | `string` | No | New task text. Omit this field to keep existing text unchanged. |

---

### `streak teams`

#### `streak teams create-team`

Create team

`POST /v2/teams`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--members` | `object[]` | Yes | Initial team members. The authenticated creator must be included. |
| `--name` | `string` | Yes | Display name for the new team. |

#### `streak teams get-current-user-teams`

List current user's teams

`GET /v2/users/me/teams`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak teams get-team`

Get team

`GET /v2/teams/{teamKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes | Key for the team to return. |

#### `streak teams update-team`

Updates a team by key. Omitted body fields are left unchanged.

`POST /v2/teams/{teamKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes | Key for the team to update. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--api-key-creation-restricted-to-owners` | `boolean` | No | Whether only team owners can create API keys. |
| `--automatically-approve-join-requests` | `boolean` | No | Whether requests to join the team are approved automatically. |
| `--automatically-send-invoice-emails` | `boolean` | No | Whether invoice emails are sent automatically for this team. |
| `--contact-org-list-permissions` | `object` | No | Permission updates keyed by system list. Omitted list entries remain unchanged. |
| `--contact-settings` | `object` | No | Complete replacement for the team's custom contact fields. Omit to leave unchanged. |
| `--contact-settings.fields` | `object` | No | Complete custom-field map keyed by stable field key. |
| `--emails-to-send-invoice-to` | `string[]` | No | Complete replacement for additional invoice-recipient email addresses. Omit to leave unchanged; send an empty set to clear. |
| `--mcp-access-restricted-to-owners` | `boolean` | No | Whether only team owners can connect to Streak through MCP. |
| `--members` | `object[]` | No | Complete replacement roster. Omit this property to leave membership unchanged. |
| `--name` | `string` | No | New display name for the team. |
| `--organization-settings` | `object` | No | Complete replacement for the team's custom organization fields. Omit to leave unchanged. |
| `--organization-settings.fields` | `object` | No | Complete custom-field map keyed by stable field key. |
| `--sharing-restricted-to-team` | `boolean` | No | Whether sharing outside the team is restricted. |

---

### `streak users`

#### `streak users create-agent-user`

Creates an agent on the team with the supplied playbook and returns its user record.

`POST /v2/teams/{teamKey}/users`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--assignment-mode` | `string` | No | MANUAL: Streak never assigns the agent. AUTOMATIC: Streak assigns the agent to every new box created in a pipeline the agent has access to. Boxes created by CSV or bulk import are excluded. Defaults to MANUAL when omitted. |
| `--avatar-icon` | `object` | No | Avatar icon for the new agent user. |
| `--avatar-icon.background-color` | `string` | No | Background color as a hex CSS color. |
| `--avatar-icon.foreground-color` | `string` | No | Icon color as a hex CSS color. |
| `--avatar-icon.icon` | `smart_toy | family_star | headset_mic | support_agent | person_search | document_search | stethoscope | insert_chart | code_xml | frame_bug | build | sell | attach_money | money_bag | delivery_truck_speed | package_2 | notifications | handshake` | No | Material Symbols icon name. |
| `--name` | `string` | Yes | Display name to assign to the new agent user. |
| `--playbook` | `string` | Yes | Markdown playbook that controls the new agent user's behavior. |
| `--status` | `string` | No | Current status of the agent. Only ACTIVE agents run and may be auto-assigned to new boxes. Defaults to ACTIVE when omitted. |
| `--triggers` | `object[]` | No | What makes the agent run. When several triggers match one event, the agent runs once. Defaults to BOX_UPDATED and MENTIONED_IN_COMMENT when omitted, and must include both otherwise. |

#### `streak users get-current-user`

Returns information about the currently authenticated user

`GET /v1/users/me`

#### `streak users get-user`

Get user by key

`GET /v1/users/{userKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--user-key` | `string` | Yes |  |

#### `streak users get-user-settings`

Get user settings

`GET /v2/users/me/settings`

#### `streak users get-users-on-team`

Returns all the users on a single team including archived users, payer only users, agents, owners and regular members.

`GET /v2/teams/{teamKey}/users`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |

#### `streak users update-user`

Update user by key

`POST /v1/users/{userKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--user-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--automatically-send-invoice-emails` | `boolean` | No | Whether invoice emails should be sent automatically. |
| `--avatar-icon` | `object` | No | Avatar icon for agent users. |
| `--avatar-icon.background-color` | `string` | No | Background color as a hex CSS color. |
| `--avatar-icon.foreground-color` | `string` | No | Icon color as a hex CSS color. |
| `--avatar-icon.icon` | `smart_toy | family_star | headset_mic | support_agent | person_search | document_search | stethoscope | insert_chart | code_xml | frame_bug | build | sell | attach_money | money_bag | delivery_truck_speed | package_2 | notifications | handshake` | No | Material Symbols icon name. |
| `--customer-specified-invoice-data` | `string` | No | Custom data that should be shown on the invoice |
| `--emails-to-send-invoice-to` | `string[]` | No | Who should receive invoices |
| `--first-name` | `string` | No | Given name for the user. |
| `--last-name` | `string` | No | Family name for the user. |
| `--timezone-id` | `string` | No | IANA timezone identifier for the user, such as America/Los_Angeles. |

#### `streak users update-user-settings`

Updates the supplied settings fields. Omitted fields remain unchanged. Specifying an individual field as null resets it to its default value.

`POST /v2/users/me/settings`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--any-box` | `boolean` | No | Notify about changes to all other boxes the user can access. When false, all anyBox* notifications are off. |
| `--any-box-data-change` | `email | desktopNotification[]` | No | Notify about data changes on any box. Ignored while anyBox is false. |
| `--any-box-new-comment` | `email | desktopNotification[]` | No | Notify about new comments on any box. Ignored while anyBox is false. |
| `--any-box-stage-change` | `email | desktopNotification[]` | No | Notify when any box changes stage. Ignored while anyBox is false. |
| `--first-tracked-thread-click` | `email | desktopNotification[]` | No | Notify the first time a tracked email is clicked. |
| `--first-tracked-thread-read` | `email | desktopNotification[]` | No | Notify the first time a tracked email is read. |
| `--followed-assigned-to-me` | `email | desktopNotification[]` | No | Notify when a box or task is assigned to the user. Ignored while followedBox is false. |
| `--followed-assigned-to-self` | `email | desktopNotification[]` | No | Notify when the user assigns a box or task to themselves. Ignored while followedBox is false. |
| `--followed-box` | `boolean` | No | Notify about changes to boxes the user follows or is assigned to. When false, all followedBox* notifications are off. |
| `--followed-box-data-change` | `email | desktopNotification[]` | No | Notify about data changes on followed boxes. Ignored while followedBox is false. |
| `--followed-box-new-comment` | `email | desktopNotification[]` | No | Notify about new comments on followed boxes. Ignored while followedBox is false. |
| `--followed-box-stage-change` | `email | desktopNotification[]` | No | Notify when a followed box changes stage. Ignored while followedBox is false. |
| `--import-job-status` | `email | desktopNotification[]` | No | Notify when a pipeline import completes. |
| `--list-indicator-type` | `pipeline | box | stage | assignedTo[]` | No | Information shown in the box indicator on Gmail thread rows. |
| `--meetings` | `email | desktopNotification[]` | No | Notify about new call logs and meeting notes. |
| `--new-box` | `email | desktopNotification[]` | No | Notify when a new box is created. |
| `--pipeline-shared` | `email | desktopNotification[]` | No | Notify when a pipeline is shared with the user. |
| `--pixel-tracking-default-on` | `boolean` | No | Turn on email tracking by default for new emails. |
| `--snippet-auto-complete` | `boolean` | No | Autocomplete snippets in compose. |
| `--streak-it` | `boolean` | No | Show the Add To Box button on Gmail thread rows. |
| `--tasks` | `email | desktopNotification[]` | No | Notify when tasks are due. |
| `--tasks-completed` | `email | desktopNotification[]` | No | Notify when others complete tasks the user created. |

---

### `streak webhooks`

#### `streak webhooks create-web-hook`

Create a webhook

`POST /v2/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--event` | `BOX_CREATE | BOX_PRESENCE_CHANGED | STAGE_CREATE | BOX_NEW_EMAIL_ADDRESS | BOX_EDIT | BOX_CHANGE_STAGE | BOX_CHANGE_PIPELINE | BOX_DELETE | COMMENT_CREATE | TASK_CREATE | TASK_COMPLETE | TASK_DUE | TASK_UPDATED | BOX_NEW_EMAIL_RECEIVED | CONTACT_CREATE | ORG_CREATE | CONTACT_UPDATE | ORG_UPDATE | CONTACT_DELETE | ORG_DELETE | MEETING_CREATE | MEETING_UPDATE | THREAD_ADDED_TO_BOX | THREAD_REMOVED_FROM_BOX` | Yes | Event to subscribe to. Contact and organization events require a team; other events require a pipeline. |
| `--pipeline-key` | `string` | No | Pipeline to watch. Must match the pipeline in the URL when one is provided. |
| `--target-url` | `string` | Yes | Nonempty URL that receives webhook deliveries. |
| `--team-key` | `string` | No | Team to watch. Must match the team in the URL when one is provided. |
| `--token` | `string` | No | Optional token to send in the webhook delivery header. |

#### `streak webhooks create-web-hook-for-pipeline`

Subscribes to a pipeline event. A body scope that conflicts with the URL returns 400.

`POST /v2/pipelines/{pipelineKey}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--event` | `BOX_CREATE | BOX_PRESENCE_CHANGED | STAGE_CREATE | BOX_NEW_EMAIL_ADDRESS | BOX_EDIT | BOX_CHANGE_STAGE | BOX_CHANGE_PIPELINE | BOX_DELETE | COMMENT_CREATE | TASK_CREATE | TASK_COMPLETE | TASK_DUE | TASK_UPDATED | BOX_NEW_EMAIL_RECEIVED | CONTACT_CREATE | ORG_CREATE | CONTACT_UPDATE | ORG_UPDATE | CONTACT_DELETE | ORG_DELETE | MEETING_CREATE | MEETING_UPDATE | THREAD_ADDED_TO_BOX | THREAD_REMOVED_FROM_BOX` | Yes | Event to subscribe to. Contact and organization events require a team; other events require a pipeline. |
| `--target-url` | `string` | Yes | Nonempty URL that receives webhook deliveries. |
| `--team-key` | `string` | No | Team to watch. Must match the team in the URL when one is provided. |
| `--token` | `string` | No | Optional token to send in the webhook delivery header. |

#### `streak webhooks create-web-hook-for-team`

Subscribes to a contact or organization event. A body scope that conflicts with the URL returns 400.

`POST /v2/teams/{teamKey}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--event` | `BOX_CREATE | BOX_PRESENCE_CHANGED | STAGE_CREATE | BOX_NEW_EMAIL_ADDRESS | BOX_EDIT | BOX_CHANGE_STAGE | BOX_CHANGE_PIPELINE | BOX_DELETE | COMMENT_CREATE | TASK_CREATE | TASK_COMPLETE | TASK_DUE | TASK_UPDATED | BOX_NEW_EMAIL_RECEIVED | CONTACT_CREATE | ORG_CREATE | CONTACT_UPDATE | ORG_UPDATE | CONTACT_DELETE | ORG_DELETE | MEETING_CREATE | MEETING_UPDATE | THREAD_ADDED_TO_BOX | THREAD_REMOVED_FROM_BOX` | Yes | Event to subscribe to. Contact and organization events require a team; other events require a pipeline. |
| `--pipeline-key` | `string` | No | Pipeline to watch. Must match the pipeline in the URL when one is provided. |
| `--target-url` | `string` | Yes | Nonempty URL that receives webhook deliveries. |
| `--token` | `string` | No | Optional token to send in the webhook delivery header. |

#### `streak webhooks delete-web-hook`

Deletes an accessible webhook subscription. A missing subscription returns 404.

`DELETE /v2/webhooks/{webHookKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--web-hook-key` | `string` | Yes |  |

#### `streak webhooks get-web-hook`

Returns a subscription created by the authenticated user, subject to its team or pipeline permissions.

`GET /v2/webhooks/{webHookKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--web-hook-key` | `string` | Yes |  |

#### `streak webhooks get-web-hooks-for-pipeline`

List pipeline webhooks

`GET /v2/pipelines/{pipelineKey}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--pipeline-key` | `string` | Yes |  |
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak webhooks get-web-hooks-for-team`

Lists accessible subscriptions, newest first. Omit limit to return all results.

`GET /v2/teams/{teamKey}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--team-key` | `string` | Yes |  |
| `--limit` | `integer (int32)` | No | Number of items to return. |
| `--page` | `integer (int32)` | No | Zero-based page number |

#### `streak webhooks update-web-hook`

Updates the destination, token or event. Omitted and null fields remain unchanged; the scope cannot change.

`POST /v2/webhooks/{webHookKey}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--web-hook-key` | `string` | Yes |  |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--event` | `string` | No | New event; must remain in the same pipeline or team event family. |
| `--target-url` | `string` | No | New nonempty URL for webhook deliveries. |
| `--token` | `string` | No | New delivery token. An empty string replaces the existing token with an empty value. |

---

## Global flags

These flags are available on every command:

| Flag | Description |
|------|-------------|
| `--dry-run` | Print the HTTP request without sending it |
| `--params <JSON>` | Merge extra parameters as JSON |
| `--format <json\|table\|yaml\|csv>` | Output format (default: `json`) |
| `--output <PATH>` | Write binary responses to a file |
| `--base-url <URL>` | Override the API base URL |
| `--no-extract` | Print the full response body instead of only the part the command returns by default |
| `--no-retry` | Disable automatic retries, including retries on network errors |
| `-q, --quiet` | Suppress stdout on success |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

Paginated commands also accept:

| Flag | Description |
|------|-------------|
| `--page-all` | Auto-paginate and stream all results |
| `--page-limit <N>` | Max pages to fetch (default: `10`) |
| `--page-delay <MS>` | Delay between page fetches in milliseconds (default: `100`) |
| `--no-pager` | Disable the pager even on interactive terminals |

Streaming commands also accept:

| Flag | Description |
|------|-------------|
| `--no-stream` | Buffer the streaming response and print it as a single value once complete |
