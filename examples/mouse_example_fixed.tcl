#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Mouse and Keyboard Input Example (Fixed)"
puts "Move mouse, click, drag, scroll - press 'q' to quit"
puts ""

ratatui::init

set running 1
set eventCount 0
set lastEvent "None"
set needsRedraw 1

# Helper function to draw the screen
proc drawScreen {eventCount lastEvent} {
    # Note: ratatui::clear is NOT needed!
    # Ratatui automatically handles screen updates efficiently
    
    set msg "Mouse & Keyboard Demo\n\n"
    append msg "Event Count: $eventCount\n"
    append msg "Last Event: $lastEvent\n\n"
    append msg "Try:\n"
    append msg "- Move mouse\n"
    append msg "- Click left/right/middle button\n"
    append msg "- Drag with mouse button\n"
    append msg "- Scroll wheel\n"
    append msg "- Press keys\n\n"
    append msg "Press 'q' key to quit"
    
    ratatui::paragraph $msg "Unified Event Demo" center
}

# Initial draw
drawScreen $eventCount $lastEvent

while {$running} {
    # Poll for ANY event (mouse or keyboard) with 100ms timeout
    set event [ratatui::poll_event 100]
    
    if {$event != ""} {
        incr eventCount
        
        # Parse event type
        set parts [split $event]
        set type [lindex $parts 0]
        set data [lrange $parts 1 end]
        
        if {$type eq "key"} {
            set key [lindex $data 0]
            set lastEvent "Key: $key"
            
            # Check for quit
            if {$key eq "q"} {
                set running 0
            }
        } elseif {$type eq "mouse"} {
            set lastEvent "Mouse: $data"
        }
        
        # Only redraw when we have an event
        drawScreen $eventCount $lastEvent
    }
    # No redraw on timeout - eliminates flicker!
}

ratatui::cleanup
puts "Example complete. Total events: $eventCount"
