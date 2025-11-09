# Performance Tips and Best Practices

## Screen Flickering Issue

### Problem

If you see screen flickering, especially when there are no events, it's because you're redrawing the screen on every loop iteration:

```tcl
# BAD - Causes flickering:
while {$running} {
    ratatui::clear          # ← Clears screen every loop
    ratatui::paragraph ...  # ← Redraws every loop
    
    set event [ratatui::poll_event 100]
    # Process event...
}
```

When `poll_event` times out (no event), the screen is still being cleared and redrawn, causing visible flicker.

### Solution

**Only redraw when something actually changes:**

```tcl
# GOOD - No flickering:
proc drawScreen {data} {
    ratatui::clear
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

### Key Principle

**Redraw only when state changes, not on every loop iteration.**

This is a fundamental principle in TUI applications:
- Event arrives → Update state → Redraw
- No event → Do nothing (no redraw)

### Performance Impact

| Pattern | Redraws per second | Flicker | CPU Usage |
|---------|-------------------|---------|-----------|
| Redraw every loop | ~10/sec | High | High |
| Redraw on event only | ~0-5/sec | None | Low |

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
    ratatui::clear
    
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
- Redraw only when state changes
- Use appropriate timeouts (50-100ms for most apps)
- Track button state if you need multi-button detection
- Use the middle button for "both buttons" actions

❌ **Don't:**
- Redraw on every loop iteration
- Use 0ms timeout (busy loop)
- Expect single events for multiple buttons
- Clear/redraw when nothing changed

**Result:** Smooth, flicker-free, responsive TUI applications! 🎉
