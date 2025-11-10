#!/usr/bin/env tclsh

lappend auto_path [file dirname [info script]]

package require ratatui

puts "=== Testing Space Key with Debug Output ==="
puts "Press Space key, then 'q' to quit"
puts "Watch for DEBUG messages in the output"
puts ""

ratatui::init

set running 1
set count 0

while {$running && $count < 3} {
    set event [ratatui::poll_event 5000]
    
    if {$event != ""} {
        incr count
        set parts [split $event]
        
        if {[lindex $parts 0] eq "key"} {
            set key [lindex $parts 1]
            
            puts "Event $count:"
            puts "  Full event: '$event'"
            puts "  Key: '$key'"
            puts "  Length: [string length $key]"
            
            if {$key eq " "} {
                puts "  >>> SPACE DETECTED! <<<"
            } elseif {$key eq ""} {
                puts "  >>> EMPTY STRING! <<<"
            } elseif {$key eq "q"} {
                puts "  >>> QUIT <<<"
                set running 0
            }
            puts ""
        }
    }
}

ratatui::cleanup
puts "Done!"
