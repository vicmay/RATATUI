#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Efficient Input Example (using wait_event - no polling!)"
puts ""

ratatui::init

set running 1
set input ""
set submissions [list]

proc drawScreen {input submissions} {
    set msg "Efficient Input (Blocking Mode)\n"
    append msg "==============================\n\n"
    append msg "Current: $input\_\n\n"
    append msg "This uses ratatui::wait_event which BLOCKS\n"
    append msg "until an event arrives. No CPU wasted polling!\n\n"
    append msg "Submitted:\n"
    
    if {[llength $submissions] == 0} {
        append msg "  (none yet)\n"
    } else {
        foreach entry $submissions {
            append msg "  - $entry\n"
        }
    }
    
    append msg "\nPress Enter to submit, Ctrl+C to exit"
    
    ratatui::paragraph $msg "Efficient Input" center
}

drawScreen $input $submissions

while {$running} {
    # BLOCKS until event arrives - no polling, no CPU waste!
    set event [ratatui::wait_event]
    
    set parts [split $event "|"]
    if {[lindex $parts 0] eq "key"} {
        set key [lindex $parts 1]
        
        if {$key eq "Enter"} {
            if {$input ne ""} {
                lappend submissions $input
                set input ""
            }
        } elseif {$key eq "Backspace"} {
            if {[string length $input] > 0} {
                set input [string range $input 0 end-1]
            }
        } elseif {$key eq "Ctrl+c"} {
            set running 0
        } elseif {$key eq " " || [string length $key] == 1} {
            append input $key
        }
        
        if {$running} {
            drawScreen $input $submissions
        }
    }
}

ratatui::cleanup
puts "\nYou submitted:"
foreach entry $submissions {
    puts "  - $entry"
}
