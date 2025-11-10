# Feature Verification Guide

This guide helps you verify that the styling system and stateful widgets are working correctly.

## 1. Styling System Verification

The styling system applies colors and text modifiers to the **selected item** in stateful widgets.

### Test Command:
```bash
tclsh test_styling.tcl
```

### What You Should See:
The test cycles through 4 different screens, each showing a list with a selected item:

1. **RED STYLE TEST** - The selected item (with `>` prefix) should be **RED and BOLD**
2. **GREEN STYLE TEST** - The selected item should be **GREEN and BOLD**
3. **YELLOW STYLE TEST** - The selected item should be **YELLOW and BOLD**
4. **CYAN STYLE TEST** - The selected item should be **CYAN** (not bold)

### How It Works:
```tcl
# Create a style with foreground color, background color, and modifiers
ratatui::style::create "red_style" "red" "black" "bold"

# Apply the style to a stateful widget
ratatui::list::stateful $items "state_id" "Title" "red_style"
```

The style is applied to whichever item is selected in the state.

---

## 2. Stateful Widgets Verification

Stateful widgets maintain selection state across renders.

### Test Command:
```bash
tclsh examples/stateful_list_example.tcl
```

### What You Should See:
- A list of fruit items
- The selection moves through the list automatically
- The `>` symbol shows which item is currently selected
- The selection animates forward, then backward

### How It Works:
```tcl
# Create a state object
ratatui::list::state::create "mylist"

# Update which item is selected
ratatui::list::state::select "mylist" 2  # Select item at index 2

# Render the list with the current state
ratatui::list::stateful $items "mylist" "Title"
```

The state persists between renders, so you can:
1. Select an item
2. Render the list
3. Change the selection
4. Render again with the new selection highlighted

---

## 3. Interactive Demo

The interactive examples respond to keyboard input in real-time.

### Test Command:
```bash
tclsh examples/interactive_list_example.tcl
```

### Controls:
- **↑ / ↓** - Move selection up/down
- **Enter** - Show selected item in title
- **Q** - Quit

### What You Should See:
- A list with emoji (🍎 🍌 🍒 etc.)
- The selected item has a `>` prefix and is highlighted
- The highlight color should be **black text on cyan background** (bold)
- As you press arrow keys, the selection moves and the highlight follows

---

## 4. Combined Features Test

### Test Command:
```bash
tclsh examples/combined_features_demo.tcl
```

This demonstrates:
- Calendar widget
- Multiple custom styles (critical=red, ok=green, attention=yellow)
- Stateful lists with different styles applied
- Stateful tables with conditional styling
- Menu navigation

---

## Troubleshooting

### "I don't see any colors"

**Possible causes:**
1. Your terminal doesn't support colors
   - Try: `echo -e "\033[31mRED\033[0m"` - if you don't see red text, your terminal doesn't support ANSI colors
   
2. Colors are disabled in your terminal
   - Check your terminal settings for color support
   
3. You're using a terminal multiplexer (tmux/screen) without proper color configuration
   - Add to `.tmux.conf`: `set -g default-terminal "screen-256color"`

### "The selection doesn't change"

**Check:**
1. Are you calling `ratatui::list::state::select` before rendering?
2. Are you using the same state_id in both the select and stateful commands?
3. Is the index within bounds? (0-based indexing)

### "Styles don't apply"

**Check:**
1. Did you create the style with `ratatui::style::create` before using it?
2. Are you passing the style name as the 4th argument to `list::stateful` or `table::stateful`?
3. Is the style name spelled correctly?

---

## Expected Behavior Summary

| Feature | What Works | What to Look For |
|---------|------------|------------------|
| **Styling** | Custom colors and modifiers | Selected item shows in the specified color |
| **Stateful List** | Selection tracking | `>` symbol moves with selection |
| **Stateful Table** | Row selection | `>>` symbol and highlight on selected row |
| **State Persistence** | State survives between renders | Selection stays when you re-render |
| **Interactive** | Keyboard navigation | Arrow keys move selection in real-time |

---

## Quick Visual Test

Run this one-liner to see if colors work:

```bash
tclsh -c 'load ./libratatuitcl.so; ratatui::init; ratatui::style::create "test" "red" "" "bold"; set items [list "Item 1" "Item 2" "Item 3"]; ratatui::list::state::create "s"; ratatui::list::state::select "s" 1; ratatui::list::stateful $items "s" "Color Test" "test"; after 3000; ratatui::cleanup'
```

You should see "Item 2" highlighted in **RED and BOLD**.
