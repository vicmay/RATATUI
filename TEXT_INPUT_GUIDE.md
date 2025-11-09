# Text Input Guide

## Overview

This guide shows how to accept complete words and sentences (not just single characters) in your Ratatui TCL applications.

The key concept is **buffering keyboard input** until the user presses Enter.

---

## Basic Concept

```tcl
# Buffer to accumulate characters
set inputBuffer ""

while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        set parts [split $event]
        if {[lindex $parts 0] eq "key"} {
            set key [lindex $parts 1]
            
            if {$key eq "Enter"} {
                # User submitted the input
                puts "User entered: $inputBuffer"
                set inputBuffer ""
            } elseif {$key eq "Backspace"} {
                # Remove last character
                set inputBuffer [string range $inputBuffer 0 end-1]
            } elseif {[string length $key] == 1} {
                # Regular character - add to buffer
                append inputBuffer $key
            }
            
            # Redraw to show updated input
            drawScreen $inputBuffer
        }
    }
}
```

---

## Three Complete Examples

### 1. Simple Input (`simple_input_example.tcl`)

**What it does:**
- Accepts complete sentences
- Shows current input with cursor
- Displays history of submissions
- Type 'quit' to exit

**Best for:**
- Simple text entry
- Command-line style interfaces
- Quick prototypes

**Run it:**
```bash
tclsh examples/simple_input_example.tcl
```

---

### 2. Advanced Input (`text_input_example.tcl`)

**What it does:**
- Full cursor control (Left/Right arrows)
- Insert characters at cursor position
- Delete at cursor (Delete key)
- Backspace before cursor
- Home/End keys
- Shows input history

**Features:**
- Cursor positioning with `[char]` notation
- Character insertion at any position
- Full editing capabilities

**Best for:**
- Text editors
- Advanced input forms
- Applications needing cursor control

**Run it:**
```bash
tclsh examples/text_input_example.tcl
```

---

### 3. Form Input (`form_input_example.tcl`)

**What it does:**
- Multiple input fields
- Tab/Shift+Tab navigation
- Form validation (all fields required)
- Submit complete forms
- Shows submission history

**Features:**
- Multi-field forms
- Field navigation
- Form submission
- Data collection

**Best for:**
- Registration forms
- Data entry applications
- Multi-field input

**Run it:**
```bash
tclsh examples/form_input_example.tcl
```

---

## Implementation Patterns

### Pattern 1: Simple Buffering

```tcl
set input ""

# In event loop:
if {$key eq "Enter"} {
    processInput $input
    set input ""
} elseif {$key eq "Backspace"} {
    set input [string range $input 0 end-1]
} elseif {[string length $key] == 1} {
    append input $key
}
```

### Pattern 2: Cursor-Based Editing

```tcl
set input ""
set cursorPos 0

# In event loop:
if {$key eq "Left"} {
    if {$cursorPos > 0} { incr cursorPos -1 }
} elseif {$key eq "Right"} {
    if {$cursorPos < [string length $input]} { incr cursorPos 1 }
} elseif {[string length $key] == 1} {
    # Insert at cursor
    set before [string range $input 0 [expr {$cursorPos - 1}]]
    set after [string range $input $cursorPos end]
    set input "$before$key$after"
    incr cursorPos
}
```

### Pattern 3: Multi-Field Forms

```tcl
set fields [list "Name" "Email" "Phone"]
set values [dict create "Name" "" "Email" "" "Phone" ""]
set currentField 0

# In event loop:
if {$key eq "Tab"} {
    set currentField [expr {($currentField + 1) % [llength $fields]}]
} elseif {[string length $key] == 1} {
    set fieldName [lindex $fields $currentField]
    set current [dict get $values $fieldName]
    dict set values $fieldName "$current$key"
}
```

---

## Key Techniques

### 1. Character Detection

**Important:** Space character needs special handling!

```tcl
# CORRECT - handles space properly:
if {$key eq " " || [string length $key] == 1} {
    # Regular character including space
    append buffer $key
}

# WRONG - misses space character:
if {[string length $key] == 1} {
    # This works for a-z, 0-9, but NOT space!
    append buffer $key
}
```

Why? The space key returns `" "` which has length 1, but the condition needs to explicitly check for it first to avoid issues with TCL's string handling.

### 2. Special Key Handling

```tcl
switch $key {
    "Enter"     { submitInput $buffer }
    "Backspace" { set buffer [string range $buffer 0 end-1] }
    "Delete"    { deleteAtCursor }
    "Left"      { moveCursorLeft }
    "Right"     { moveCursorRight }
    "Home"      { set cursorPos 0 }
    "End"       { set cursorPos [string length $buffer] }
    "Tab"       { nextField }
    "Ctrl+c"    { exit }
}
```

### 3. Cursor Visualization

```tcl
# Show cursor as underscore at end
set display "${buffer}_"

# Show cursor as brackets around character
set before [string range $buffer 0 [expr {$cursorPos - 1}]]
set at [string index $buffer $cursorPos]
set after [string range $buffer [expr {$cursorPos + 1}] end]
set display "$before\[$at\]$after"
```

### 4. Input Validation

```tcl
proc validateEmail {email} {
    return [regexp {^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$} $email]
}

if {$key eq "Enter"} {
    if {[validateEmail $buffer]} {
        # Valid email
        submitInput $buffer
    } else {
        set statusMsg "Invalid email format"
    }
}
```

---

## Common Use Cases

### Command-Line Interface

```tcl
set prompt "> "
set command ""

proc drawCLI {prompt command history} {
    set msg "Command Line Interface\n\n"
    
    # Show history
    foreach line $history {
        append msg "$line\n"
    }
    
    # Show current prompt
    append msg "$prompt$command\_"
    
    ratatui::paragraph $msg "CLI" left
}

# In event loop:
if {$key eq "Enter"} {
    lappend history "$prompt$command"
    set output [executeCommand $command]
    lappend history $output
    set command ""
}
```

### Chat Application

```tcl
set messages [list]
set currentMessage ""

proc drawChat {messages currentMessage username} {
    set msg "Chat Room\n"
    append msg "=========\n\n"
    
    # Show messages
    foreach m $messages {
        append msg "$m\n"
    }
    
    append msg "\n"
    append msg "$username: $currentMessage\_"
    
    ratatui::paragraph $msg "Chat" left
}

# In event loop:
if {$key eq "Enter" && $currentMessage ne ""} {
    lappend messages "$username: $currentMessage"
    sendToServer $currentMessage
    set currentMessage ""
}
```

### Search Box

```tcl
set searchQuery ""
set results [list]

proc drawSearch {searchQuery results} {
    set msg "Search\n"
    append msg "======\n\n"
    append msg "Query: $searchQuery\_\n\n"
    append msg "Results:\n"
    
    foreach result $results {
        append msg "  - $result\n"
    }
    
    ratatui::paragraph $msg "Search" left
}

# In event loop:
if {[string length $key] == 1} {
    append searchQuery $key
    # Update results in real-time
    set results [searchDatabase $searchQuery]
    drawSearch $searchQuery $results
}
```

---

## Best Practices

### 1. Always Redraw After Input Changes

```tcl
# GOOD:
if {[string length $key] == 1} {
    append buffer $key
    drawScreen $buffer  # ← Redraw immediately
}

# BAD:
if {[string length $key] == 1} {
    append buffer $key
    # No redraw - user won't see their input!
}
```

### 2. Handle Empty Input

```tcl
if {$key eq "Enter"} {
    if {$buffer ne ""} {
        processInput $buffer
    } else {
        set statusMsg "Cannot submit empty input"
    }
}
```

### 3. Provide Visual Feedback

```tcl
# Show cursor
set display "${buffer}_"

# Show character count
set display "$buffer (${[string length $buffer]} chars)"

# Show status
set statusMsg "Ready to accept input..."
```

### 4. Support Common Shortcuts

```tcl
# Ctrl+C to exit
if {$key eq "Ctrl+c"} { exit }

# Ctrl+U to clear line
if {$key eq "Ctrl+u"} { set buffer "" }

# Ctrl+W to delete word
if {$key eq "Ctrl+w"} { 
    set buffer [regsub {\s*\S+\s*$} $buffer ""]
}
```

---

## Performance Tips

### Only Redraw on Input Changes

```tcl
while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        # Process event and update buffer
        # ...
        
        # Only redraw if something changed
        drawScreen $buffer
    }
    # No redraw on timeout!
}
```

### Limit History Display

```tcl
# Show only last 10 entries
set displayHistory [lrange $history end-9 end]
```

### Debounce Real-Time Search

```tcl
set lastSearchTime 0

if {[string length $key] == 1} {
    append searchQuery $key
    
    set now [clock milliseconds]
    if {$now - $lastSearchTime > 300} {
        # Only search every 300ms
        set results [searchDatabase $searchQuery]
        set lastSearchTime $now
    }
}
```

---

## Testing

Run the test suite:
```bash
tclsh test_text_input.tcl
```

Tests cover:
- ✅ Character buffering
- ✅ Backspace handling
- ✅ Cursor positioning
- ✅ Character insertion

---

## Summary

### Three Approaches

1. **Simple** - `simple_input_example.tcl`
   - Basic text entry
   - Append-only
   - Easy to understand

2. **Advanced** - `text_input_example.tcl`
   - Cursor control
   - Insert/delete anywhere
   - Full editing

3. **Forms** - `form_input_example.tcl`
   - Multiple fields
   - Navigation
   - Validation

### Key Concepts

- **Buffer input** until Enter is pressed
- **Redraw** after each change
- **Handle special keys** (Backspace, arrows, etc.)
- **Provide feedback** (cursor, status messages)

### When to Use

- ✅ Command-line interfaces
- ✅ Chat applications
- ✅ Search boxes
- ✅ Forms and data entry
- ✅ Text editors
- ✅ Any application needing text input

---

**Start with `simple_input_example.tcl` and build from there!** 🚀
