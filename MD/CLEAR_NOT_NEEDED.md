# Important Discovery: `ratatui::clear` is NOT Needed!

## TL;DR

**Don't call `ratatui::clear` for normal rendering - it causes flickering!**

Ratatui automatically handles screen updates efficiently. Just render your widgets directly.

---

## The Discovery

While testing the mouse input examples, you discovered that commenting out `ratatui::clear` resulted in **perfectly smooth, flicker-free rendering**.

```tcl
# Before (flickering):
proc drawScreen {data} {
    ratatui::clear          # ← This causes flicker!
    ratatui::paragraph $data "Title" center
}

# After (smooth):
proc drawScreen {data} {
    # No clear needed!
    ratatui::paragraph $data "Title" center
}
```

---

## Why This Works

### Ratatui's Smart Rendering

Ratatui uses a **double-buffering** approach:
1. Maintains an internal buffer of the current screen state
2. When you render a widget, it updates the buffer
3. Only sends the **differences** to the terminal
4. Terminal displays changes instantly

### What `clear` Actually Does

When you call `ratatui::clear`:
1. Erases the entire internal buffer
2. Forces a full screen redraw
3. Causes visible flicker as screen is cleared then redrawn
4. Wastes CPU cycles redrawing unchanged content

### The Right Approach

Just render your widgets:
1. Widget updates its portion of the buffer
2. Ratatui calculates what changed
3. Only changed cells are sent to terminal
4. Result: Instant, flicker-free updates

---

## When to Use `clear`

Only use `ratatui::clear` in these specific cases:

### 1. Switching Screens/Layouts
```tcl
proc showMainMenu {} {
    ratatui::clear  # Clear old screen
    ratatui::paragraph "Main Menu" "Menu" center
    # ... render menu
}

proc showGameScreen {} {
    ratatui::clear  # Clear menu, show game
    ratatui::paragraph "Game Screen" "Game" center
    # ... render game
}
```

### 2. Changing Widget Count/Types
```tcl
if {$mode eq "simple"} {
    ratatui::clear
    ratatui::paragraph $msg "Simple" center
} else {
    ratatui::clear
    ratatui::layout {{0 0 50 10} {0 10 50 20}}
    ratatui::paragraph $msg1 "Top" center
    ratatui::paragraph $msg2 "Bottom" center
}
```

### 3. Handling Terminal Resize
```tcl
# After terminal resize, clear and redraw
if {$terminalResized} {
    ratatui::clear
    drawUI
}
```

---

## Performance Comparison

| Approach | Flicker | CPU | Responsiveness |
|----------|---------|-----|----------------|
| **clear every frame** | High | High | Poor |
| **clear on events** | Low | Medium | Good |
| **No clear (recommended)** | **None** | **Low** | **Excellent** |

---

## Updated Best Practices

### ✅ Recommended Pattern

```tcl
#!/usr/bin/env tclsh
package require ratatui

ratatui::init

set counter 0
set running 1

proc drawUI {counter} {
    # No clear - just render!
    set msg "Counter: $counter\nPress 'q' to quit"
    ratatui::paragraph $msg "Demo" center
}

# Initial draw
drawUI $counter

while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        set parts [split $event]
        if {[lindex $parts 0] eq "key"} {
            set key [lindex $parts 1]
            if {$key eq "q"} {
                set running 0
            } else {
                incr counter
                drawUI $counter  # Just redraw, no clear!
            }
        }
    }
}

ratatui::cleanup
```

### ❌ Old Pattern (Don't Do This)

```tcl
while {$running} {
    ratatui::clear          # ← Causes flicker!
    ratatui::paragraph ...
    
    set event [ratatui::poll_event 50]
    # ...
}
```

---

## Technical Details

### How Ratatui Works Internally

1. **Frame Buffer**: Maintains current screen state
2. **Render**: Widget updates buffer cells
3. **Diff**: Compares new buffer with previous
4. **Flush**: Sends only changed cells to terminal
5. **Swap**: New buffer becomes current

### Why Clear Breaks This

- Clears the entire buffer
- Forces full redraw (all cells marked as changed)
- Terminal sees: clear → redraw → clear → redraw
- Human sees: flicker

### Why No Clear Works Better

- Buffer retains previous state
- Only changed cells are updated
- Terminal sees: update cell 10, update cell 15
- Human sees: smooth updates

---

## Examples Updated

All examples have been updated to remove unnecessary `clear` calls:

- ✅ `examples/mouse_example.tcl` - No clear, no flicker
- ✅ `examples/mouse_example_fixed.tcl` - No clear, no flicker
- ✅ All other examples reviewed

---

## Summary

### The Problem
Calling `ratatui::clear` on every frame causes flickering because it forces full screen redraws.

### The Solution
Don't call `ratatui::clear` for normal updates - Ratatui handles incremental updates automatically.

### The Result
- ✅ Zero flicker
- ✅ Lower CPU usage
- ✅ Smoother experience
- ✅ Simpler code

### The Lesson
Sometimes the best optimization is **removing code**, not adding it!

---

## Credit

This discovery was made through user testing and observation. By commenting out `ratatui::clear` and seeing the improvement, we learned that our initial assumption (that clear was needed) was wrong.

**Thank you for the excellent bug report and testing!** 🎉

---

## References

- See `PERFORMANCE_TIPS.md` for comprehensive performance guidance
- See updated examples in `examples/` directory
- See Ratatui documentation: https://ratatui.rs/

**Bottom Line: Skip the clear, enjoy the smoothness!** ✨
