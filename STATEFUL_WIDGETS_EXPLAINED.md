# Stateful Widgets Explained

## What Are Stateful Widgets?

Stateful widgets maintain **selection state** that persists across multiple renders. This allows you to:

1. **Track which item is selected** in a list or table
2. **Update the selection** programmatically or via user input
3. **Render the widget** with the current selection highlighted
4. **Maintain multiple independent states** for different widgets

## How They Work

### Traditional (Stateless) Widgets

```tcl
# Every time you render, you have to manually track selection
set items [list "Item 1" "Item 2" "Item 3"]
ratatui::list $items "My List"
# No way to show which item is "selected"
```

### Stateful Widgets

```tcl
# 1. Create a state object (once)
ratatui::list::state::create "mylist"

# 2. Set which item is selected
ratatui::list::state::select "mylist" 1  # Select item at index 1

# 3. Render with the state
ratatui::list::stateful $items "mylist" "My List"
# The selected item (index 1) is now highlighted with > symbol

# 4. Update selection later
ratatui::list::state::select "mylist" 2  # Now select item 2

# 5. Re-render - the highlight moves to item 2
ratatui::list::stateful $items "mylist" "My List"
```

## Key Concepts

### 1. State Objects

States are identified by a **string ID** that you choose:

```tcl
ratatui::list::state::create "fruits"
ratatui::list::state::create "vegetables"
ratatui::table::state::create "employees"
```

Each state is **independent** - changing one doesn't affect others.

### 2. Selection

The state tracks which item (by index) is currently selected:

```tcl
# Select first item (index 0)
ratatui::list::state::select "mylist" 0

# Select third item (index 2)
ratatui::list::state::select "mylist" 2

# Deselect all (not currently supported, but you can select -1 or out of bounds)
```

### 3. Rendering

When you render a stateful widget, it shows:
- **All items** in the list/table
- **Highlight symbol** (> for lists, >> for tables) next to the selected item
- **Highlight style** (color/formatting) applied to the selected item

```tcl
# Basic rendering
ratatui::list::stateful $items "state_id" "Title"

# With custom style
ratatui::list::stateful $items "state_id" "Title" "style_name"
```

## Visual Examples

### List State

```
┌My List────────────┐
│  Item 0           │  <- Not selected
│> Item 1           │  <- SELECTED (highlighted)
│  Item 2           │  <- Not selected
│  Item 3           │  <- Not selected
└───────────────────┘
```

### Table State

```
┌Employee Table─────────────────────┐
│Column 1  Column 2    Column 3     │
├───────────────────────────────────┤
│  Alice   Engineering  95000       │  <- Not selected
│>> Bob     Marketing    75000      │  <- SELECTED (highlighted)
│  Carol   Sales        82000       │  <- Not selected
└───────────────────────────────────┘
```

## Complete Example

```tcl
#!/usr/bin/env tclsh
load ./libratatuitcl.so

ratatui::init

# Create items
set fruits [list "🍎 Apple" "🍌 Banana" "🍒 Cherry"]

# Create state
ratatui::list::state::create "fruit_list"

# Create custom highlight style (green background)
ratatui::style::create "selected" "black" "green" "bold"

# Animation loop
for {set i 0} {$i < 3} {incr i} {
    # Update which item is selected
    ratatui::list::state::select "fruit_list" $i
    
    # Render with current selection
    ratatui::list::stateful $fruits "fruit_list" "Pick a Fruit" "selected"
    
    # Wait before next frame
    after 1000
}

ratatui::cleanup
```

## Use Cases

### 1. Animated Selection

Move the selection automatically (like a loading animation):

```tcl
for {set i 0} {$i < [llength $items]} {incr i} {
    ratatui::list::state::select "mylist" $i
    ratatui::list::stateful $items "mylist" "Loading..."
    after 500
}
```

### 2. Interactive Navigation

Respond to keyboard input to move selection:

```tcl
while {1} {
    # Render current state
    ratatui::list::stateful $items "mylist" "Use ↑↓ arrows"
    
    # Get key press
    set key [ratatui::poll_key 100]
    
    if {$key == "Up"} {
        # Move selection up
        set selected [expr {max(0, $selected - 1)}]
        ratatui::list::state::select "mylist" $selected
    } elseif {$key == "Down"} {
        # Move selection down
        set selected [expr {min([llength $items] - 1, $selected + 1)}]
        ratatui::list::state::select "mylist" $selected
    } elseif {$key == "q"} {
        break
    }
}
```

### 3. Multiple Independent Selections

Track different selections in different parts of your UI:

```tcl
# Left panel: file list
ratatui::list::state::create "files"
ratatui::list::state::select "files" 0

# Right panel: action menu
ratatui::list::state::create "actions"
ratatui::list::state::select "actions" 2

# Each maintains its own selection
```

## API Reference

### List State

```tcl
# Create a new list state
ratatui::list::state::create "state_id"

# Set selected index (0-based)
ratatui::list::state::select "state_id" $index

# Render list with state
ratatui::list::stateful $items "state_id" "Title" ?style_name?
```

### Table State

```tcl
# Create a new table state
ratatui::table::state::create "state_id"

# Set selected row (0-based)
ratatui::table::state::select "state_id" $row_index

# Render table with state
ratatui::table::stateful $rows "state_id" "Title" ?style_name?
```

## Testing

### Quick Tests

```bash
# Test list state
tclsh test_stateful.tcl

# Test table state
tclsh test_stateful_table.tcl

# Test interactive navigation
tclsh examples/interactive_list_example.tcl
```

### What to Look For

✅ **Working correctly:**
- The `>` or `>>` symbol appears next to the selected item
- The symbol moves when you update the selection
- Multiple states maintain independent selections
- Highlight style (color) is applied to the selected item

❌ **Not working:**
- No highlight symbol appears
- Symbol doesn't move when selection changes
- All items are highlighted (or none are)
- States interfere with each other

## Common Patterns

### Pattern 1: Menu Navigation

```tcl
set menu_items [list "New File" "Open File" "Save" "Exit"]
ratatui::list::state::create "menu"
set selected 0

while {1} {
    ratatui::list::state::select "menu" $selected
    ratatui::list::stateful $menu_items "menu" "Main Menu"
    
    set key [ratatui::poll_key 100]
    if {$key == "Up"} { set selected [expr {max(0, $selected - 1)}] }
    if {$key == "Down"} { set selected [expr {min(3, $selected + 1)}] }
    if {$key == "Enter"} { 
        # Execute selected menu item
        break
    }
}
```

### Pattern 2: Data Browser

```tcl
set data [list \
    [list "Alice" "25" "Engineer"] \
    [list "Bob" "30" "Designer"] \
    [list "Carol" "28" "Manager"] \
]

ratatui::table::state::create "browser"
ratatui::table::state::select "browser" 0

# User can browse through rows
```

### Pattern 3: Progress Indicator

```tcl
set steps [list "Initializing..." "Loading data..." "Processing..." "Complete!"]
ratatui::list::state::create "progress"

for {set i 0} {$i < 4} {incr i} {
    ratatui::list::state::select "progress" $i
    ratatui::list::stateful $steps "progress" "Installation Progress"
    after 2000
}
```

## Summary

**Stateful widgets = Selection tracking + Persistent state + Visual highlighting**

They're essential for:
- Interactive menus and navigation
- Data browsing (tables, lists)
- Progress indicators
- Multi-panel UIs with independent selections

The state is stored in Rust (in a global HashMap) and persists across renders, making it easy to build dynamic, interactive TUIs.
