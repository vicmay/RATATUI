# Ratatui TCL Extension

A TCL package wrapper for the Rust TUI library [Ratatui](https://github.com/ratatui-org/ratatui).

## Requirements

- Rust (latest stable version)
- TCL 8.6 or later
- TCL development libraries (tcl-dev or tcl-devel package)
- pkg-config

## Platform Support

The library is **cross-platform** and can be built for:
- ✅ **Linux** (`.so` extension)
- ✅ **macOS** (`.dylib` extension)
- ✅ **Windows** (`.dll` extension)
- ✅ **BSD** (FreeBSD, OpenBSD, NetBSD - `.so` extension)

All platforms use the same source code with conditional compilation for platform-specific optimizations.

## Building

```bash
make build
```

Or manually:

```bash
cargo build --release

# Linux/BSD
cp target/release/libratatuitcl.so .

# macOS
cp target/release/libratatuitcl.dylib .

# Windows
copy target\release\ratatuitcl.dll .
```

### Platform-Specific Notes

**macOS:**
```bash
# Load in TCL
load ./target/release/libratatuitcl.dylib
```

**Windows:**
```tcl
# Load in TCL (use forward slashes or escaped backslashes)
load ./target/release/ratatuitcl.dll
```

**Linux/BSD:**
```tcl
# Load in TCL
load ./target/release/libratatuitcl.so
```

## Installation

```bash
make install prefix=/usr/local
```

Or manually copy the library and pkgIndex.tcl to your TCL library path.

## Usage

```tcl
package require ratatui

# Initialize the terminal
ratatui::init

# Draw some text
ratatui::draw "Hello, Ratatui from TCL!"

# Render a block widget with title
ratatui::render "My Title"

# Display a list
set items [list "Item 1" "Item 2" "Item 3"]
ratatui::list $items "My List"

# Display a table
set rows [list [list "Name" "Age"] [list "Alice" "25"] [list "Bob" "30"]]
ratatui::table $rows "My Table"

# Display a progress gauge
ratatui::gauge 0.75 "75% Complete"

# Display a bar chart
set data [list [list "Jan" "100"] [list "Feb" "150"] [list "Mar" "200"]]
ratatui::barchart $data "Sales Chart"

# Cleanup when done
ratatui::cleanup
```

## API

### `ratatui::init`

Initializes the terminal for ratatui. Must be called before any drawing operations.

### `ratatui::cleanup`

Cleans up and restores the terminal. Should be called when done with ratatui.

### `ratatui::draw text`

Draws the given text in a bordered paragraph widget with automatic text wrapping.

**Example:**
```tcl
ratatui::draw "This is a long text that will be automatically wrapped to fit the terminal width."
```

### `ratatui::render ?title?`

Renders a simple block widget with borders. If a title is provided, it will be displayed centered at the top.

**Example:**
```tcl
ratatui::render "My Block Title"
```

### `ratatui::list items ?title?`

Displays a list widget with the provided items. The items should be a TCL list.

**Example:**
```tcl
set items [list "First item" "Second item" "Third item"]
ratatui::list $items "My List"
```

### `ratatui::table rows ?title?`

Displays a table widget. Each row should be a list of cells. The first row determines the number of columns.

**Example:**
```tcl
set rows [list \
    [list "Name" "Age" "Role"] \
    [list "Alice" "25" "Engineer"] \
    [list "Bob" "30" "Designer"]]
ratatui::table $rows "Employee Table"
```

### `ratatui::gauge ratio label`

Displays a progress gauge widget. The ratio should be a value between 0.0 and 1.0.

**Example:**
```tcl
ratatui::gauge 0.65 "65% Complete"
```

### `ratatui::linegauge ratio label ?title?`

Displays a compact single-line progress indicator. The ratio should be a value between 0.0 and 1.0. Optional title parameter adds a border with title.

**Example:**
```tcl
ratatui::linegauge 0.75 "Loading..." "Progress"
ratatui::linegauge 0.5 "50%"
```

### `ratatui::barchart data ?title?`

Displays a bar chart. The data should be a list of pairs, where each pair is `{label value}`.

**Example:**
```tcl
set data [list \
    [list "Q1" "1250"] \
    [list "Q2" "1890"] \
    [list "Q3" "2100"]]
ratatui::barchart $data "Quarterly Sales"
```

### `ratatui::clear`

Clears the terminal screen.

**Example:**
```tcl
ratatui::clear
```

### `ratatui::sparkline data ?title?`

Displays a sparkline widget for visualizing data trends. The data should be a list of numeric values.

**Example:**
```tcl
set data [list 10 20 15 25 30 20 35 40]
ratatui::sparkline $data "Trend"
```

### `ratatui::tabs titles selected`

Displays a tabs widget. The titles should be a list of tab names, and selected is the index of the currently selected tab (0-based).

**Example:**
```tcl
set tabs [list "Home" "Settings" "About"]
ratatui::tabs $tabs 0
```

### `ratatui::scrollbar orientation content_length viewport_start viewport_length`

Displays a scrollbar widget. Orientation can be "vertical" or "horizontal". The other parameters define the scrollbar state.

**Example:**
```tcl
ratatui::scrollbar vertical 100 20 10
```

### `ratatui::layout direction constraints`

Displays a layout with multiple areas. Direction can be "horizontal" or "vertical". Constraints is a list of layout constraints like "Percentage(50)" or "Length(20)".

**Example:**
```tcl
set constraints [list "Percentage(50)" "Percentage(50)"]
ratatui::layout horizontal $constraints
```

### `ratatui::paragraph text ?title? ?alignment?`

Displays a paragraph widget with optional title and alignment. Alignment can be "left", "center", or "right".

**Example:**
```tcl
ratatui::paragraph "This is a centered paragraph." "Title" center
```

### `ratatui::block ?title? ?borders?`

Displays a block widget with optional title and border configuration. Borders can be:
- `"all"` or `"1"` - All four borders (default)
- `"none"` or `"0"` - No borders
- Custom combinations using `|` separator: `"top|bottom"`, `"left|right"`, `"top|left|right"`, etc.
- Individual sides: `"top"`, `"bottom"`, `"left"`, `"right"` (or short forms: `"t"`, `"b"`, `"l"`, `"r"`)

**Examples:**
```tcl
ratatui::block "My Block" all
ratatui::block "Top and Bottom" "top|bottom"
ratatui::block "Three Sides" "top|left|right"
ratatui::block "No Borders" none
```

### `ratatui::read_key`

Reads a key press from the keyboard (blocking). Returns the key name as a string (e.g., "a", "Enter", "Left", "Ctrl+c", etc.).

**Example:**
```tcl
set key [ratatui::read_key]
puts "You pressed: $key"
```

### `ratatui::poll_key ?timeout_ms?`

Polls for a key press with an optional timeout in milliseconds. Returns the key name if a key was pressed, or an empty string if timeout occurred. If timeout is not specified, defaults to 0 (non-blocking).

**Example:**
```tcl
set key [ratatui::poll_key 100]
if {$key != ""} {
    puts "Key pressed: $key"
}
```

### `ratatui::wait_key`

Waits for a key press (blocking, no timeout). Returns the key name.

**Example:**
```tcl
set key [ratatui::wait_key]
puts "You pressed: $key"
```

### `ratatui::poll_mouse ?timeout_ms?`

Polls for mouse events with an optional timeout in milliseconds. Returns a mouse event string if an event occurred, or an empty string if timeout occurred. If timeout is not specified, defaults to 0 (non-blocking).

**Mouse Event Format:**
- `down <col> <row> <button>` - Mouse button pressed
- `up <col> <row> <button>` - Mouse button released
- `drag <col> <row> <button>` - Mouse dragged with button held
- `move <col> <row>` - Mouse moved (no button)
- `scroll <col> <row> <direction>` - Mouse wheel scrolled (up/down/left/right)

Where `<button>` is one of: `left`, `right`, `middle`

**Example:**
```tcl
set mouse [ratatui::poll_mouse 100]
if {$mouse != ""} {
    puts "Mouse event: $mouse"
    # Example: "down 10 5 left" means left button pressed at column 10, row 5
}
```

### `ratatui::chart datasets ?title?`

Displays a line chart with one or more datasets. Each dataset is a list containing a name and a list of {x y} coordinate pairs. The chart automatically calculates appropriate bounds from the data.

**Example:**
```tcl
# Single dataset
set data1 [list [list 0 0] [list 1 2] [list 2 1] [list 3 4]]
set dataset1 [list "Series 1" $data1]
ratatui::chart [list $dataset1] "My Chart"

# Multiple datasets
set data2 [list [list 0 1] [list 1 3] [list 2 2] [list 3 5]]
set dataset2 [list "Series 2" $data2]
ratatui::chart [list $dataset1 $dataset2] "Multi-Series Chart"
```

### `ratatui::canvas::create canvas_id x_min x_max y_min y_max`

Creates a canvas with the specified coordinate bounds for drawing custom graphics.

**Example:**
```tcl
# Create a canvas with bounds from -10 to 10 on both axes
ratatui::canvas::create "mycanvas" -10.0 10.0 -10.0 10.0
```

### `ratatui::canvas::line canvas_id x1 y1 x2 y2 ?color?`

Draws a line on the canvas from (x1, y1) to (x2, y2).

**Example:**
```tcl
ratatui::canvas::line "mycanvas" -8.0 -8.0 8.0 8.0 "red"
```

### `ratatui::canvas::rectangle canvas_id x y width height ?color?`

Draws a rectangle on the canvas at position (x, y) with the specified width and height.

**Example:**
```tcl
ratatui::canvas::rectangle "mycanvas" -3.0 -2.0 6.0 4.0 "green"
```

### `ratatui::canvas::circle canvas_id x y radius ?color?`

Draws a circle on the canvas centered at (x, y) with the specified radius.

**Example:**
```tcl
ratatui::canvas::circle "mycanvas" 0.0 0.0 5.0 "blue"
```

### `ratatui::canvas::points canvas_id points_list ?color?`

Draws a collection of points on the canvas. The points_list should be a list of {x y} coordinate pairs.

**Example:**
```tcl
set points [list [list -7.0 0.0] [list -6.0 1.0] [list -5.0 0.0]]
ratatui::canvas::points "mycanvas" $points "cyan"
```

### `ratatui::canvas::clear canvas_id`

Clears all shapes from the canvas. Useful for animations.

**Example:**
```tcl
ratatui::canvas::clear "mycanvas"
```

### `ratatui::canvas::render canvas_id ?title?`

Renders the canvas with all its shapes to the terminal.

**Example:**
```tcl
ratatui::canvas::render "mycanvas" "My Drawing"
```

#### Supported Colors

All canvas drawing commands support the following color names:
- black, red, green, yellow, blue, magenta, cyan, white
- gray/grey, darkgray/darkgrey
- lightred, lightgreen, lightyellow, lightblue, lightmagenta, lightcyan

#### Key Names Returned

The keyboard input commands return key names in the following format:
- Regular characters: "a", "b", "1", "2", etc.
- Special keys: "Enter", "Esc", "Tab", "Backspace", "Delete", "Insert"
- Arrow keys: "Up", "Down", "Left", "Right"
- Function keys: "F1", "F2", ..., "F12"
- Modifiers: "Ctrl+a", "Alt+b", "Shift+c", etc.
- Other: "Home", "End", "PageUp", "PageDown", etc.

## Complete Widget List

The following widgets are available in the ratatui TCL package:

1. **Block** - Basic container with borders and title (with custom border support!)
2. **Paragraph** - Text display with wrapping and alignment
3. **List** - List of items
4. **Table** - Tabular data display
5. **Gauge** - Progress indicator (horizontal bar)
6. **LineGauge** - Compact single-line progress indicator
7. **BarChart** - Bar chart visualization
8. **Chart** - Line chart with multiple datasets
9. **Sparkline** - Compact line chart for trends
10. **Tabs** - Tab navigation widget
11. **Scrollbar** - Scrollbar indicator
12. **Layout** - Split terminal into multiple areas
13. **Canvas** - Low-level drawing widget for custom graphics (NEW!)

## Input Handling

- **poll_key** - Non-blocking keyboard input with timeout
- **read_key** - Blocking keyboard input
- **wait_key** - Alias for read_key
- **poll_mouse** - Non-blocking mouse input with timeout (NEW!)

## Examples

Several example scripts are provided in the `examples/` directory:

- `example.tcl` - Basic usage example
- `examples/widgets_demo.tcl` - Demo of basic widgets
- `examples/comprehensive_demo.tcl` - Comprehensive demo of all widgets
- `examples/list_example.tcl` - List widget example
- `examples/table_example.tcl` - Table widget example
- `examples/gauge_example.tcl` - Progress gauge example
- `examples/linegauge_example.tcl` - Line gauge example
- `examples/custom_borders_example.tcl` - Custom borders demo
- `examples/barchart_example.tcl` - Bar chart example
- `examples/chart_example.tcl` - Line chart example
- `examples/canvas_example.tcl` - Canvas drawing demo (NEW!)
- `examples/canvas_animation.tcl` - Animated canvas demo (NEW!)
- `examples/canvas_plot.tcl` - Function plotting with canvas (NEW!)
- `examples/mouse_example.tcl` - Mouse input demo
- `examples/sparkline_example.tcl` - Sparkline example
- `examples/tabs_example.tcl` - Tabs example
- `examples/scrollbar_example.tcl` - Scrollbar example
- `examples/layout_example.tcl` - Layout example
- `examples/paragraph_example.tcl` - Paragraph example
- `examples/block_example.tcl` - Block example
- `examples/keyboard_input_example.tcl` - Keyboard input example
- `examples/interactive_demo.tcl` - Interactive demo with keyboard navigation

Run any example with:
```bash
tclsh examples/comprehensive_demo.tcl
```

For an interactive example with keyboard input:
```bash
tclsh examples/interactive_demo.tcl
```

## Testing

### Automated Tests

Run the automated test suite:

```bash
tclsh test_working.tcl
```

This tests:
- ✓ poll_key with timeout (no input)
- ✓ Drawing and clearing
- ✓ Multiple poll_key calls

### Interactive Tests

Test keyboard input interactively:

```bash
tclsh examples/debug_key_test.tcl
```

Press various keys to test detection. Press 'q' to quit.

### All Tests

See `TEST_SUITE.md` for complete testing documentation.

## License

This project is provided as-is. Ratatui is licensed under the MIT license.

