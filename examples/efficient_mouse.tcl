#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Efficient Mouse & Keyboard (using wait_event)"
puts ""

ratatui::init

set running 1
set eventCount 0
set lastEvent "None"

proc drawScreen {eventCount lastEvent} {
    set msg "Efficient Event Handling\n"
    append msg "========================\n\n"
    append msg "Event Count: $eventCount\n"
    append msg "Last Event: $lastEvent\n\n"
    append msg "This uses ratatui::wait_event which BLOCKS\n"
    append msg "until ANY event (mouse or keyboard) arrives.\n"
    append msg "Zero CPU usage when idle!\n\n"
    append msg "Try:\n"
    append msg "- Move mouse\n"
    append msg "- Click buttons\n"
    append msg "- Press keys\n"
    append msg "- Scroll wheel\n\n"
    append msg "Press 'q' or Ctrl+C to quit"
    
    ratatui::paragraph $msg "Efficient Events" center
}

drawScreen $eventCount $lastEvent

while {$running} {
    # BLOCKS until ANY event arrives - no polling!
    set event [ratatui::wait_event]
    
    incr eventCount
    set parts [split $event "|"]
    set type [lindex $parts 0]
    
    if {$type eq "key"} {
        set key [lindex $parts 1]
        set lastEvent "Key: $key"
        
        if {$key eq "q" || $key eq "Ctrl+c"} {
            set running 0
        }
    } elseif {$type eq "mouse"} {
        set data [lrange $parts 1 end]
        set lastEvent "Mouse: $data"
    }
    
    if {$running} {
        drawScreen $eventCount $lastEvent
    }
}

ratatui::cleanup
puts "\nProcessed $eventCount events"
