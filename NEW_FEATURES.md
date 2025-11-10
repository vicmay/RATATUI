# New Features Guide

This document describes the three new medium-priority features that have been implemented:

## 1. Calendar Widget 📅

Display monthly calendars with optional date selection and highlighting.

### API

```tcl
ratatui::calendar year month ?selected_day? ?title?
```

### Parameters
- `year` - Year (e.g., 2025)
- `month` - Month number (1-12)
- `selected_day` - Optional day to highlight (1-31)
- `title` - Optional title for the calendar

### Example

```tcl
# Display November 2025 with day 9 selected
ratatui::calendar 2025 11 9 "November 2025"

# Display December 2025 without selection
ratatui::calendar 2025 12 "" "December 2025"

# Display calendar without title
ratatui::calendar 2024 12 25
```

### Features
- Full date handling with time crate
- Month and weekday headers with styling
- Optional day selection highlighting
- Optional border with title
- Proper calendar layout

---

## 2. Styling System 🎨

Create and apply custom styles with colors and text modifiers.

### API

```tcl
# Create a style
ratatui::style::create name ?fg? ?bg? ?modifiers?

# Get a style (verify it exists)
ratatui::style::get name
```

### Parameters
- `name` - Unique style identifier
- `fg` - Foreground color (optional)
- `bg` - Background color (optional)
- `modifiers` - Text modifiers separated by `|` (optional)

### Supported Colors
- `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `gray`/`grey`
- `darkgray`/`darkgrey`, `white`
- `lightred`, `lightgreen`, `lightyellow`, `lightblue`, `lightmagenta`, `lightcyan`

### Supported Modifiers
- `bold` - Bold text
- `italic` - Italic text
- `underlined` - Underlined text
- `dim` - Dimmed text
- `reversed` - Reversed colors
- `crossed_out` - Crossed out text

### Example

```tcl
# Create various styles
ratatui::style::create "error" "red" "black" "bold"
ratatui::style::create "success" "green" "" "bold"
ratatui::style::create "warning" "yellow" "" "bold|italic"
ratatui::style::create "info" "cyan" "" "italic"
ratatui::style::create "highlight" "black" "yellow" "bold"

# Use styles with stateful widgets
ratatui::list::stateful $items "mylist" "Error Log" "error"
```

### Features
- 16 named colors
- Multiple text modifiers
- Persistent style storage
- Integration with stateful widgets
- Combine multiple modifiers with `|`

---

## 3. Stateful Widgets 🎯

Manage widget state for interactive lists and tables with selection tracking.

### List State API

```tcl
# Create a list state
ratatui::list::state::create state_id

# Select an item
ratatui::list::state::select state_id index

# Render stateful list
ratatui::list::stateful items state_id ?title? ?style_name?
```

### Table State API

```tcl
# Create a table state
ratatui::table::state::create state_id

# Select a row
ratatui::table::state::select state_id index

# Render stateful table
ratatui::table::stateful rows state_id ?title? ?style_name?
```

### Parameters
- `state_id` - Unique identifier for the widget state
- `index` - Zero-based index of item/row to select
- `items`/`rows` - List of items or table rows
- `title` - Optional title
- `style_name` - Optional style to apply to selected item

### Example - Stateful List

```tcl
# Create state
ratatui::list::state::create "mylist"

# Create items
set items [list "Apple" "Banana" "Cherry" "Date"]

# Select second item (index 1)
ratatui::list::state::select "mylist" 1

# Render with custom style
ratatui::style::create "selected" "black" "cyan" "bold"
ratatui::list::stateful $items "mylist" "Fruits" "selected"
```

### Example - Stateful Table

```tcl
# Create state
ratatui::table::state::create "mytable"

# Create table data
set rows [list \
    [list "Alice" "25" "Engineer"] \
    [list "Bob" "30" "Designer"] \
    [list "Charlie" "35" "Manager"] \
]

# Select first row
ratatui::table::state::select "mytable" 0

# Render with custom style
ratatui::style::create "highlight" "yellow" "" "bold"
ratatui::table::stateful $rows "mytable" "Employees" "highlight"
```

### Features
- Persistent state storage
- Selection tracking for lists and tables
- Visual indicators ("> " prefix for selected items)
- Integration with styling system
- Multiple independent states
- Easy state updates

---

## Running the Examples

Seven example files demonstrate the new features:

### Animated Demos (Auto-play)
These examples run automatically and show the features in action:

```bash
# Calendar widget
./examples/calendar_example.tcl

# Styling system
./examples/styling_example.tcl

# Stateful list widget (animated)
./examples/stateful_list_example.tcl

# Stateful table widget (animated)
./examples/stateful_table_example.tcl

# Combined demo of all features
./examples/combined_features_demo.tcl
```

### Interactive Demos (Keyboard Control)
These examples respond to your keyboard input:

```bash
# Interactive list - Use ↑↓ arrows, Enter, Q to quit
./examples/interactive_list_example.tcl

# Interactive table - Use ↑↓ arrows, Home, End, Enter, Q to quit
./examples/interactive_table_example.tcl
```

---

## Integration Example

Here's how to use all three features together:

```tcl
#!/usr/bin/env tclsh
load ./libratatuitcl.so

ratatui::init

# 1. Create custom styles
ratatui::style::create "selected" "black" "cyan" "bold"
ratatui::style::create "normal" "white" "" ""

# 2. Create stateful list
ratatui::list::state::create "menu"
set menu [list "View Calendar" "Edit Tasks" "Settings" "Exit"]

# 3. Navigate menu
for {set i 0} {$i < [llength $menu]} {incr i} {
    ratatui::list::state::select "menu" $i
    ratatui::list::stateful $menu "menu" "Main Menu" "selected"
    after 1000
}

# 4. Show calendar when "View Calendar" is selected
ratatui::list::state::select "menu" 0
ratatui::list::stateful $menu "menu" "Main Menu" "selected"
after 1000

ratatui::calendar 2025 11 9 "November 2025"
after 2000

ratatui::cleanup
```

---

## Implementation Details

### Calendar Widget
- Uses `ratatui::widgets::calendar::Monthly`
- Requires `widget-calendar` feature flag
- Date handling via `time` crate
- Month/weekday headers with styling

### Styling System
- Global `HashMap<String, Style>` for persistent storage
- 16 named colors from ratatui's `Color` enum
- 6 text modifiers from ratatui's `Modifier` enum
- Thread-safe with `Mutex`

### Stateful Widgets
- Global `HashMap<String, WidgetState>` for state storage
- `WidgetState` enum for different widget types
- Visual selection indicators
- Integration with styling system
- Thread-safe with `Mutex`

---

## Performance Notes

- All state storage uses efficient `HashMap` lookups
- Styles are created once and reused
- Widget states persist across renders
- No memory leaks - states are stored until program exit or manual cleanup

---

## Future Enhancements

Possible improvements for future versions:
- State persistence to disk
- More widget types (Gauge, Sparkline with state)
- Animation support for state transitions
- Theme presets (dark, light, etc.)
- RGB color support
- State change callbacks
