# Examples Guide

This directory contains examples demonstrating the ratatui TCL bindings.

## Types of Examples

### 1. Animated Demos (Auto-play)
These examples run automatically and demonstrate features through animations:

- **calendar_example.tcl** - Shows calendar widget with different months and selections
- **styling_example.tcl** - Demonstrates custom styles with different colors and modifiers
- **stateful_list_example.tcl** - Animated list with selection cycling
- **stateful_table_example.tcl** - Animated table with selection cycling
- **combined_features_demo.tcl** - Comprehensive demo of all new features

**Note**: These examples use `after` commands to create timed animations. They don't respond to keyboard input during the animation.

### 2. Interactive Demos (Keyboard Control)
These examples respond to your keyboard input in real-time:

- **interactive_list_example.tcl** - Navigate a list with arrow keys
  - `↑` / `↓` - Move selection
  - `Enter` - Select item
  - `Q` - Quit

- **interactive_table_example.tcl** - Navigate a table with arrow keys
  - `↑` / `↓` - Move selection
  - `Home` - Jump to first row
  - `End` - Jump to last row
  - `Enter` - Show details
  - `Q` - Quit

### 3. Other Examples
Additional examples for core widgets:

- **barchart_example.tcl** - Bar chart visualization
- **block_example.tcl** - Block widget with borders
- **comprehensive_demo.tcl** - Overview of all widgets
- And many more...

## Running Examples

All examples are executable:

```bash
# Run an animated demo
./examples/calendar_example.tcl

# Run an interactive demo
./examples/interactive_list_example.tcl
```

Or run with tclsh:

```bash
tclsh examples/calendar_example.tcl
```

## Important Notes

### Terminal Mode
When `ratatui::init` is called, the terminal enters "raw mode":
- Normal terminal output (like `puts`) won't display correctly
- The terminal is in an alternate screen buffer
- Keyboard input is captured directly

This is why:
1. **Animated demos** don't show `puts` output - they're in raw mode
2. **Interactive demos** use `ratatui::poll_key` to read keyboard input
3. Always call `ratatui::cleanup` to restore normal terminal mode

### Debugging
If an example crashes or you exit without cleanup:
- Your terminal may appear broken
- Type `reset` and press Enter to restore it
- Or close and reopen your terminal

### Creating Your Own Examples

**For animated demos:**
```tcl
ratatui::init
# Use after for timing
ratatui::render_something
after 1000
ratatui::cleanup
```

**For interactive demos:**
```tcl
ratatui::init
set running 1
while {$running} {
    ratatui::render_something
    set key [ratatui::poll_key 100]
    # Handle $key
}
ratatui::cleanup
```

## Troubleshooting

**Q: The animated demo seems stuck**
- It's not stuck, it's just running through its animation sequence
- Wait for it to complete, or press Ctrl+C to interrupt

**Q: The interactive demo doesn't respond to keys**
- Make sure you're using the interactive examples (not animated ones)
- Check that your terminal supports the key codes

**Q: I see garbage characters or the terminal is broken**
- Run `reset` command or close/reopen terminal
- Always ensure `ratatui::cleanup` is called

**Q: Why don't I see my `puts` output?**
- In raw mode, `puts` doesn't display properly
- Use the title parameter of widgets to show messages
- Or write to a log file for debugging

**Q: Emoji or Unicode characters show as question marks**
- TCL uses CESU-8 encoding internally, which can cause issues with emoji
- The examples now use ASCII characters instead of emoji to avoid this
- If you need Unicode support, add these lines at the start:
  ```tcl
  # -*- coding: utf-8 -*-
  fconfigure stdout -encoding utf-8
  fconfigure stderr -encoding utf-8
  ```
- Note: Even with proper encoding configuration, some emoji may not display correctly due to TCL's internal string representation

## Feature Showcase

### New Features (Medium Priority)
1. **Calendar Widget** - `calendar_example.tcl`
2. **Styling System** - `styling_example.tcl`
3. **Stateful Widgets** - `interactive_list_example.tcl`, `interactive_table_example.tcl`

### Previously Implemented
- Line Chart - `chart_example.tcl`
- Line Gauge - `linegauge_example.tcl`
- Mouse Input - `mouse_example.tcl`
- Custom Borders - `block_example.tcl`

See `MISSING_FEATURES.md` for complete feature coverage.
