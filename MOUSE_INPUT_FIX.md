# Mouse Input Fix

## Problem Identified

The original `poll_mouse` implementation had a critical flaw:

**When `poll_mouse` was called, it would consume ALL events from the event queue, including keyboard events.** This meant:
- If you polled for mouse events, keyboard events would be lost
- You couldn't quit with 'q' while polling for mouse
- The application would appear to hang

## Root Cause

The issue was in how events are handled:

```rust
// OLD CODE (BROKEN):
if event::poll(timeout).unwrap_or(false) {
    match read_event() {
        Ok(Event::Mouse(mouse_event)) => { /* return mouse event */ }
        Ok(_) => {} // PROBLEM: Keyboard events consumed and discarded!
        Err(_) => {}
    }
}
```

When a keyboard event arrived, `poll_mouse` would read it, see it wasn't a mouse event, discard it, and return empty. The keyboard event was lost forever.

## Solution

### Option 1: poll_event (RECOMMENDED)

Created a new unified event polling function that returns BOTH mouse and keyboard events:

```tcl
set event [ratatui::poll_event 100]

if {$event != ""} {
    set parts [split $event]
    set type [lindex $parts 0]
    
    if {$type eq "key"} {
        set key [lindex $parts 1]
        # Handle keyboard input
    } elseif {$type eq "mouse"} {
        set mouse_data [lrange $parts 1 end]
        # Handle mouse input
    }
}
```

**Event Format:**
- `"key q"` - Keyboard event (q key pressed)
- `"mouse down 10 5 left"` - Mouse event (left button down at column 10, row 5)
- `""` - No event (timeout)

### Option 2: poll_mouse (FIXED)

Updated `poll_mouse` to loop and skip non-mouse events:

```rust
// NEW CODE (FIXED):
loop {
    if elapsed >= timeout { return empty; }
    
    if event::poll(small_timeout).unwrap_or(false) {
        match read_event() {
            Ok(Event::Mouse(mouse_event)) => { return mouse_event; }
            Ok(_) => { continue; } // Skip non-mouse events, keep polling
            Err(_) => { continue; }
        }
    }
}
```

**However**, this still has issues:
- Keyboard events are still consumed (just not returned)
- Less efficient (busy polling)
- Can miss keyboard events if mouse is very active

## Recommendation

**Use `poll_event` instead of separate `poll_key` and `poll_mouse` calls.**

### Good Pattern (Using poll_event)

```tcl
while {$running} {
    ratatui::clear
    ratatui::paragraph $msg "Demo" center
    
    set event [ratatui::poll_event 100]
    
    if {$event != ""} {
        set parts [split $event]
        set type [lindex $parts 0]
        
        if {$type eq "key"} {
            set key [lindex $parts 1]
            if {$key eq "q"} { set running 0 }
        } elseif {$type eq "mouse"} {
            # Handle mouse
        }
    }
}
```

### Bad Pattern (Separate polling)

```tcl
# DON'T DO THIS:
while {$running} {
    set mouse [ratatui::poll_mouse 100]  # Consumes keyboard events!
    set key [ratatui::poll_key 0]        # Will never get events
    
    if {$key eq "q"} { set running 0 }   # Won't work!
}
```

## Why Events, Not Polling?

You asked: "Why aren't we using events?"

**We ARE using events!** Crossterm provides an event-based API:
- `event::poll()` checks if an event is available
- `read_event()` reads the next event from the queue

The issue wasn't with using events vs polling - it was with **consuming events of the wrong type**.

The terminal generates events (keyboard press, mouse click, etc.) and puts them in a queue. Our code polls this queue. The problem was discarding events we didn't want instead of leaving them for the next poll.

## Migration Guide

### If you were using poll_mouse:

**Before:**
```tcl
set mouse [ratatui::poll_mouse 100]
if {$mouse != ""} {
    # Handle mouse
}
```

**After (Option 1 - Recommended):**
```tcl
set event [ratatui::poll_event 100]
if {$event != ""} {
    set parts [split $event]
    if {[lindex $parts 0] eq "mouse"} {
        set mouse [lrange $parts 1 end]
        # Handle mouse
    }
}
```

**After (Option 2 - Still works but not ideal):**
```tcl
# poll_mouse now works but still not recommended
set mouse [ratatui::poll_mouse 100]
if {$mouse != ""} {
    # Handle mouse
}
```

## Examples

### Fixed Example
See `examples/mouse_example_fixed.tcl` for a working example using `poll_event`.

### Test
Run `tclsh test_poll_event.tcl` to verify the fix.

## Summary

- ✅ **poll_event** - Use this for applications with both mouse and keyboard
- ⚠️ **poll_mouse** - Fixed but still consumes keyboard events
- ✅ **poll_key** - Still works fine for keyboard-only apps
- ✅ **read_key** / **wait_key** - Still work fine for blocking keyboard input

**Recommendation:** Use `poll_event` for any application that needs both mouse and keyboard input.
