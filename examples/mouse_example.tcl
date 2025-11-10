#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Mouse Input Example (Using poll_event)"
puts "Move mouse, click, drag, scroll - press 'q' to quit"
puts ""

ratatui::init

set running 1
set eventCount 0
set lastEvent "None"

# Helper function to draw the screen
proc drawScreen {eventCount lastEvent} {
    # Note: ratatui::clear is NOT needed!
    # Ratatui automatically handles screen updates efficiently
    
    set msg "Mouse Input Demo\n\n"
    append msg "Event Count: $eventCount\n"
    append msg "Last Event: $lastEvent\n\n"
    append msg "Try:\n"
    append msg "- Move mouse\n"
    append msg "- Click left/right/middle button\n"
    append msg "- Drag with mouse button\n"
    append msg "- Scroll wheel\n\n"
    append msg "Press 'q' key to quit"
    
    ratatui::paragraph $msg "Mouse Demo" center
}

# Initial draw
drawScreen $eventCount $lastEvent

while {$running} {
    # Poll for ANY event (mouse or keyboard) with 100ms timeout
    set event [ratatui::poll_event 100]
    
    if {$event != ""} {
        set parts [split $event "|"]
        set type [lindex $parts 0]
        set data [lrange $parts 1 end]
        
        if {$type eq "key"} {
            set key [lindex $data 0]
            if {$key eq "q"} {
                set running 0
            }
        } elseif {$type eq "mouse"} {
            incr eventCount
            set lastEvent "Mouse: $data"
            
            # Only redraw when we have a mouse event
            drawScreen $eventCount $lastEvent
        }
    }
    # No redraw on timeout - eliminates flicker!
}

ratatui::cleanup
puts "Mouse example complete. Total events: $eventCount"
