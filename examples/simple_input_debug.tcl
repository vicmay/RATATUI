#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Simple Text Input with Debugging"
puts "Type text and press Enter to submit"
puts ""

ratatui::init

set running 1
set currentInput ""
set submissions [list]
set debugLog [list]

proc drawScreen {currentInput submissions debugLog} {
    set msg "Simple Text Input (DEBUG MODE)\n"
    append msg "=================\n\n"
    append msg "Current: $currentInput\_\n\n"
    
    # Show debug info
    append msg "Debug Log (last 5 events):\n"
    append msg "-------------------------\n"
    if {[llength $debugLog] == 0} {
        append msg "(no events yet)\n"
    } else {
        set start [expr {max(0, [llength $debugLog] - 5)}]
        for {set i $start} {$i < [llength $debugLog]} {incr i} {
            append msg "[lindex $debugLog $i]\n"
        }
    }
    append msg "\n"
    
    append msg "Submitted Entries:\n"
    append msg "------------------\n"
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
    append msg "Type 'quit' to exit\n"
    append msg "Try Ctrl+C to test exit"
    
    ratatui::paragraph $msg "Text Input Debug" left
}

# Initial draw
drawScreen $currentInput $submissions $debugLog

while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
	    puts "event is $event"
        set parts [split $event |]
	puts "parts $parts"
        if {[lindex $parts 0] eq "key"} {
            set key [lindex $parts 1]
            
            # DEBUG: Log the key details
            set debug "Key='$key' Len=[string length $key] Hex=[binary encode hex [encoding convertto utf-8 $key]]"
            lappend debugLog $debug
            
            if {$key eq "Enter"} {
                lappend debugLog "→ Action: Submit"
                # Submit the input
                if {$currentInput ne ""} {
                    if {$currentInput eq "quit"} {
                        set running 0
                    } else {
                        lappend submissions $currentInput
                        set currentInput ""
                        drawScreen $currentInput $submissions $debugLog
                    }
                }
            } elseif {$key eq "Backspace"} {
                lappend debugLog "→ Action: Backspace"
                # Remove last character
                if {[string length $currentInput] > 0} {
                    set currentInput [string range $currentInput 0 end-1]
                    drawScreen $currentInput $submissions $debugLog
                }
            } elseif {$key eq "Ctrl+c"} {
                lappend debugLog "→ Action: Exit (Ctrl+c)"
                # Exit immediately
                set running 0
            } elseif {$key eq " "} {
                lappend debugLog "→ Action: Add SPACE"
                # Space character
                append currentInput $key
                drawScreen $currentInput $submissions $debugLog
            } elseif {[string length $key] == 1} {
                lappend debugLog "→ Action: Add char"
                # Add character to input
                append currentInput $key
                drawScreen $currentInput $submissions $debugLog
            } else {
                lappend debugLog "→ Action: IGNORED (not recognized)"
                drawScreen $currentInput $submissions $debugLog
            }
        }
    }
}

ratatui::cleanup
puts "\nYou submitted:"
foreach entry $submissions {
    puts "  - $entry"
}
puts "\nDebug log:"
foreach entry $debugLog {
    puts "  $entry"
}
