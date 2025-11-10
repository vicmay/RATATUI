#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Simple Text Input Example"
puts "Type complete sentences and press Enter"
puts ""

ratatui::init

set running 1
set currentInput ""
set submissions [list]

proc drawScreen {currentInput submissions} {
    set msg "Simple Text Input\n"
    append msg "=================\n\n"
    append msg "Current: $currentInput\_\n\n"
    append msg "Submitted Entries:\n"
    
    if {[llength $submissions] == 0} {
        append msg "  (none yet)\n"
    } else {
        set count 1
        foreach entry $submissions {
            append msg "  $count. $entry\n"
            incr count
        }
    }
    
    append msg "\n"
    append msg "Press Enter to submit\n"
    append msg "Type 'quit' to exit"
    
    ratatui::paragraph $msg "Text Input" center
}

# Initial draw
drawScreen $currentInput $submissions

while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        # Event is a TCL list: {key <char>} or {mouse ...}
        if {[lindex $event 0] eq "key"} {
            set key [lindex $event 1]
            
            if {$key eq "Enter"} {
                # Submit the input
                if {$currentInput ne ""} {
                    if {$currentInput eq "quit"} {
                        set running 0
                    } else {
                        lappend submissions $currentInput
                        set currentInput ""
                        drawScreen $currentInput $submissions
                    }
                }
            } elseif {$key eq "Backspace"} {
                # Remove last character
                if {[string length $currentInput] > 0} {
                    set currentInput [string range $currentInput 0 end-1]
                    drawScreen $currentInput $submissions
                }
            } elseif {$key eq "Ctrl+c"} {
                # Exit immediately
                set running 0
            } elseif {$key eq " " || [string length $key] == 1} {
                # Add character to input (including space)
                append currentInput $key
                drawScreen $currentInput $submissions
            }
        }
    }
}

ratatui::cleanup
puts "\nYou submitted:"
foreach entry $submissions {
    puts "  - $entry"
}
