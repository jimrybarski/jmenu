# jmenu

Turns a JSON description of widgets into a GUI form. When the user presses Submit, the window closes and their selections are printed to stdout as JSON. Intended for scripts that need a user to assess, classify, or configure structured input.

## Example

```
jmenu --json '{
  "title": "New classes",
  "widgets": [
    {"type": "row", "children": [
      {"type": "label", "text": "Intro to Welding"},
      {"type": "button_group", "id": "welding",
       "options": ["Ignore forever", "Dismiss", "Open"], "default": "Dismiss"}
    ]}
  ]
}'
```

Output after pressing Submit:

```json
{"welding":"Dismiss"}
```

## Usage

```
jmenu [--input FILE | --json STRING]
```

Reads the description from stdin unless `--input` or `--json` is given (these two are mutually exclusive).

**Exit codes:** `0` submitted (JSON on stdout) · `1` cancelled via Esc or closing the window (nothing on stdout) · `2` invalid or unreadable input (message on stderr) · `3` GUI failure.

## Input format

A JSON object. Unknown fields are rejected.

| Field | Required | Description |
|---|---|---|
| `title` | yes | Window title; non-empty. |
| `widgets` | yes | Array of widgets, displayed top to bottom. |
| `width`, `height` | no | Initial window size in logical pixels; positive numbers. Each omitted dimension is fitted to the content (capped at 90% of the monitor, beyond which the form scrolls). |

Each widget is an object with a `type` field. Widgets that produce output have a required `id`, which must be non-empty and unique across the whole form; it is the key in the output object. Widgets are separated by horizontal lines. The form scrolls if it doesn't fit; Submit stays pinned at the bottom.

## Widgets

`*` marks required options. `label` is an optional caption shown before the widget.

| `type` | Options | Output (under `id`) |
|---|---|---|
| `label` | `text`*: string to display | none |
| `row` | `children`*: array of widgets, placed side by side on one line. Rows may nest. | none (children output individually) |
| `button_group` | `id`*; `label`; `options`*: non-empty array of strings; `default`: one of `options` (none selected if absent) | selected option string, or `null` |
| `radio` | same as `button_group` | selected option string, or `null` |
| `dropdown` | same as `button_group` | selected option string, or `null` |
| `checkbox` | `id`*; `label`*: text beside the box; `default`: bool (`false`) | `true` / `false` |
| `slider` | `id`*; `label`; `min`*, `max`*: numbers, `min <= max`; `step`: positive number (continuous); `default`: number in `[min, max]` (`min`); `integer`: bool, round to whole numbers (`false`) | number; JSON integer if `integer` is true |
| `text` | `id`*; `label`; `default`: string (`""`); `multiline`: bool (`false`) | string |
| `date` | `id`*; `label`; `default`: `"YYYY-MM-DD"` (today) | `"YYYY-MM-DD"` string (always present; there is no empty state) |
| `file` | `id`*; `label`; `mode`: `"open"` (default), `"save"` or `"directory"`; `default`: path string (none) | path string, or `null` if nothing chosen |

`button_group` is a mutually exclusive choice, like `radio`; its buttons do **not** submit the form. Once an option is selected it cannot be deselected.

## Output

A single JSON object `{id: value}` on one line of stdout, containing every widget that has an `id`. Keys are sorted alphabetically, not in display order.
