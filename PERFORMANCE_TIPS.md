# Performance Tips and Best Practices

## Screen Flickering Issue

### Important Discovery

**`ratatui::clear` is NOT needed for normal rendering!** 

Ratatui's terminal backend automatically handles screen updates efficiently. When you render a widget, it only updates the changed portions of the screen. Calling `ratatui::clear` explicitly is what causes flickering.

### Problem

If you see screen flickering, it's because you're calling `ratatui::clear` on every loop iteration:

```tcl
# BAD - Causes flickering:
while {$running} {
    ratatui::clear          # ← This causes flicker!
    ratatui::paragraph ...  # ← This alone is fine
    
    set event [ratatui::poll_event 100]
    # Process event...
}
```

When `poll_event` times out (no event), the screen is still being cleared, causing visible flicker.

### Solution

**Simply don't call `ratatui::clear` - just render your widgets!**

```tcl
# BEST - No flickering, simplest approach:
proc drawScreen {data} {
    # No ratatui::clear needed!
    ratatui::paragraph $data "Title" center
}

# Draw once initially
drawScreen $initialData

while {$running} {
    set event [ratatui::poll_event 100]
    
    if {$event != ""} {
        # Process event and update data
        # ...
        
        # Only redraw when we have an event
        drawScreen $updatedData
    }
    # No redraw on timeout!
}
```

**Alternative:** If you need to clear (e.g., changing layouts), only do it when needed:

```tcl
# GOOD - Clear only when changing screens:
proc drawScreen {data clearFirst} {
    if {$clearFirst} {
        ratatui::clear
    }
    ratatui::paragraph $data "Title" center
}

# Clear on first draw
drawScreen $initialData 1

while {$running} {
    set event [ratatui::poll_event 100]
    
    if {$event != ""} {
        # Normal updates don't need clear
        drawScreen $updatedData 0
    }
}
```

### Key Principles

1. **Don't call `ratatui::clear` unless you need to change the entire screen layout**
   - Ratatui handles incremental updates automatically
   - Widgets only redraw what changed
   
2. **Redraw only when state changes, not on every loop iteration**
   - Event arrives → Update state → Redraw
   - No event → Do nothing (no redraw)

### Performance Impact

| Pattern | Redraws per second | Flicker | CPU Usage |
|---------|-------------------|---------|-----------|
| Clear + redraw every loop | ~10/sec | **High** | High |
| Redraw on event only (with clear) | ~0-5/sec | Low | Medium |
| Redraw on event only (no clear) | ~0-5/sec | **None** | **Low** |

**Best approach:** Redraw on events only, without calling `clear`.

---

## Mouse Button Behavior

### Multiple Buttons Pressed

**Question:** "Pressing both right and left buttons only shows the button that was pressed last"

**Answer:** This is **correct and expected behavior**. Here's why:

#### How Mouse Events Work

Mouse events are discrete, individual events:

1. Press left button → Event: `mouse down 10 5 left`
2. Press right button (while left is held) → Event: `mouse down 10 5 right`
3. Release left button → Event: `mouse up 10 5 left`
4. Release right button → Event: `mouse up 10 5 right`

Each event reports ONE button action. The terminal/crossterm doesn't report "both buttons pressed" as a single event.

#### Why This Is Fine

1. **You have a middle button** - If you need a "both buttons" action, use the middle button
2. **You can track state** - If you need to know multiple buttons are down:

```tcl
set leftDown 0
set rightDown 0

while {$running} {
    set event [ratatui::poll_event 100]
    
    if {$event != ""} {
        set parts [split $event]
        if {[lindex $parts 0] eq "mouse"} {
            set action [lindex $parts 1]
            set button [lindex $parts 4]
            
            if {$action eq "down"} {
                if {$button eq "left"} { set leftDown 1 }
                if {$button eq "right"} { set rightDown 1 }
            } elseif {$action eq "up"} {
                if {$button eq "left"} { set leftDown 0 }
                if {$button eq "right"} { set rightDown 0 }
            }
            
            # Check if both are down
            if {$leftDown && $rightDown} {
                puts "Both buttons pressed!"
            }
        }
    }
}
```

3. **This is standard behavior** - All terminal applications work this way

#### Summary

- ✅ **Normal:** Each event reports one button
- ✅ **Use middle button:** For "both buttons" actions
- ✅ **Track state:** If you need to know multiple buttons are down
- ❌ **Not a bug:** This is how terminal mouse events work

---

## Other Performance Tips

### 1. Use Appropriate Timeouts

```tcl
# For interactive apps (responsive)
set event [ratatui::poll_event 50]   # 50ms = ~20 FPS

# For monitoring apps (less responsive, lower CPU)
set event [ratatui::poll_event 250]  # 250ms = ~4 FPS

# For games (very responsive)
set event [ratatui::poll_event 16]   # 16ms = ~60 FPS
```

### 2. Batch Updates

If you have multiple changes, batch them:

```tcl
# BAD - Multiple redraws:
proc updateField1 {value} {
    global field1
    set field1 $value
    drawScreen  # ← Redraw
}

proc updateField2 {value} {
    global field2
    set field2 $value
    drawScreen  # ← Redraw again!
}

# GOOD - Single redraw:
proc updateFields {value1 value2} {
    global field1 field2
    set field1 $value1
    set field2 $value2
    drawScreen  # ← Redraw once
}
```

### 3. Minimize Widget Complexity

```tcl
# If you have a complex UI, consider:
# - Using simpler widgets when possible
# - Reducing the number of widgets per screen
# - Using layout to organize efficiently
```

### 4. Avoid Busy Loops

```tcl
# BAD - Busy loop (100% CPU):
while {$running} {
    set event [ratatui::poll_event 0]  # No timeout!
    # ...
}

# GOOD - Reasonable timeout:
while {$running} {
    set event [ratatui::poll_event 50]  # 50ms timeout
    # ...
}
```

---

## Example: Optimized Event Loop

```tcl
#!/usr/bin/env tclsh

package require ratatui

ratatui::init

set running 1
set counter 0
set lastKey "None"
set lastMouse "None"

proc drawUI {counter lastKey lastMouse} {
    # No ratatui::clear needed - Ratatui handles updates automatically!
    
    set msg "Optimized Event Loop\n\n"
    append msg "Counter: $counter\n"
    append msg "Last Key: $lastKey\n"
    append msg "Last Mouse: $lastMouse\n\n"
    append msg "Press 'q' to quit"
    
    ratatui::paragraph $msg "Demo" center
}

# Initial draw
drawUI $counter $lastKey $lastMouse

while {$running} {
    # Poll with reasonable timeout (50ms = ~20 FPS)
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        set parts [split $event]
        set type [lindex $parts 0]
        
        if {$type eq "key"} {
            set key [lindex $parts 1]
            set lastKey $key
            incr counter
            
            if {$key eq "q"} {
                set running 0
            }
        } elseif {$type eq "mouse"} {
            set lastMouse [lrange $parts 1 end]
            incr counter
        }
        
        # Only redraw when we have an event
        if {$running} {
            drawUI $counter $lastKey $lastMouse
        }
    }
    # No redraw on timeout - no flicker!
}

ratatui::cleanup
puts "Done! Processed $counter events"
```

---

## Troubleshooting

### Still seeing flicker?

1. **Check your loop** - Are you calling `ratatui::clear` outside the event check?
2. **Check your timeout** - Very short timeouts (<10ms) can cause issues
3. **Check your terminal** - Some terminals have refresh rate limits

### High CPU usage?

1. **Increase timeout** - Use 50-100ms instead of 0-10ms
2. **Remove busy loops** - Always use a timeout with `poll_event`
3. **Profile your code** - The issue might be in your event processing, not the UI

### Mouse feels laggy?

1. **Decrease timeout** - Use 16-50ms for responsive mouse tracking
2. **Filter mouse move events** - If you don't need every movement:

```tcl
if {$type eq "mouse"} {
    set action [lindex $parts 1]
    if {$action ne "move"} {
        # Only process clicks, drags, scrolls
        # Ignore move events for better performance
    }
}
```

---

## Summary

✅ **Do:**
- **Skip `ratatui::clear` for normal rendering** - Ratatui handles updates automatically
- Redraw only when state changes (not every loop)
- Use appropriate timeouts (50-100ms for most apps)
- Track button state if you need multi-button detection
- Use the middle button for "both buttons" actions

❌ **Don't:**
- Call `ratatui::clear` on every frame (causes flicker)
- Redraw on every loop iteration (even without events)
- Use 0ms timeout (busy loop)
- Expect single events for multiple buttons pressed

### When to Use `ratatui::clear`

Only use `ratatui::clear` when:
- Switching between completely different screens/layouts
- You need to erase everything and start fresh
- Changing the number or type of widgets displayed

For normal updates (text changes, counters, status updates), just re-render the widget - no clear needed!

**Result:** Smooth, flicker-free, responsive TUI applications! 🎉
