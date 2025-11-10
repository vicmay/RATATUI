#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Text Input Example"
puts "Type text and press Enter to submit"
puts "Press Ctrl+C or type 'quit' to exit"
puts ""

ratatui::init

set running 1
set inputBuffer ""
set cursorPos 0
set history [list]
set statusMsg "Ready to accept input..."

proc drawUI {inputBuffer cursorPos history statusMsg} {
    # Build the display
    set msg "Text Input Demo\n"
    append msg "================\n\n"
    
    # Show current input with cursor
    append msg "Input: "
    if {$inputBuffer eq ""} {
        append msg "_"
    } else {
        # Insert cursor marker
        set beforeCursor [string range $inputBuffer 0 [expr {$cursorPos - 1}]]
        set atCursor [string index $inputBuffer $cursorPos]
        set afterCursor [string range $inputBuffer [expr {$cursorPos + 1}] end]
        
        if {$atCursor eq ""} {
            append msg "$beforeCursor\_"
        } else {
            append msg "$beforeCursor\[$atCursor\]$afterCursor"
        }
    }
    append msg "\n\n"
    
    # Show status
    append msg "Status: $statusMsg\n\n"
    
    # Show history (last 5 entries)
    append msg "History:\n"
    append msg "--------\n"
    if {[llength $history] == 0} {
        append msg "(no entries yet)\n"
    } else {
        set start [expr {max(0, [llength $history] - 5)}]
        set count 1
        for {set i $start} {$i < [llength $history]} {incr i} {
            append msg "[expr {$i + 1}]. [lindex $history $i]\n"
        }
    }
    append msg "\n"
    
    # Show instructions
    append msg "Commands:\n"
    append msg "---------\n"
    append msg "Type text and press Enter to submit\n"
    append msg "Backspace to delete\n"
    append msg "Left/Right arrows to move cursor\n"
    append msg "Type 'quit' and press Enter to exit\n"
    append msg "Ctrl+C to exit immediately"
    
    ratatui::paragraph $msg "Text Input Demo" left
}

# Initial draw
drawUI $inputBuffer $cursorPos $history $statusMsg

while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        set parts [split $event "|"]
        set type [lindex $parts 0]
        
        if {$type eq "key"} {
            set key [lindex $parts 1]
            set needsRedraw 1
            
            # Handle special keys
            if {$key eq "Enter"} {
                # Submit the input
                if {$inputBuffer ne ""} {
                    # Check for quit command
                    if {$inputBuffer eq "quit"} {
                        set running 0
                        set needsRedraw 0
                    } else {
                        lappend history $inputBuffer
                        set statusMsg "Submitted: '$inputBuffer'"
                        set inputBuffer ""
                        set cursorPos 0
                    }
                } else {
                    set statusMsg "Cannot submit empty input"
                }
                
            } elseif {$key eq "Backspace"} {
                # Delete character before cursor
                if {$cursorPos > 0} {
                    set before [string range $inputBuffer 0 [expr {$cursorPos - 2}]]
                    set after [string range $inputBuffer $cursorPos end]
                    set inputBuffer "$before$after"
                    incr cursorPos -1
                    set statusMsg "Ready to accept input..."
                }
                
            } elseif {$key eq "Delete"} {
                # Delete character at cursor
                if {$cursorPos < [string length $inputBuffer]} {
                    set before [string range $inputBuffer 0 [expr {$cursorPos - 1}]]
                    set after [string range $inputBuffer [expr {$cursorPos + 1}] end]
                    set inputBuffer "$before$after"
                    set statusMsg "Ready to accept input..."
                }
                
            } elseif {$key eq "Left"} {
                # Move cursor left
                if {$cursorPos > 0} {
                    incr cursorPos -1
                }
                
            } elseif {$key eq "Right"} {
                # Move cursor right
                if {$cursorPos < [string length $inputBuffer]} {
                    incr cursorPos 1
                }
                
            } elseif {$key eq "Home"} {
                # Move to start
                set cursorPos 0
                
            } elseif {$key eq "End"} {
                # Move to end
                set cursorPos [string length $inputBuffer]
                
            } elseif {$key eq "Ctrl+c"} {
                # Exit immediately
                set running 0
                set needsRedraw 0
                
            } elseif {$key eq " " || [string length $key] == 1} {
                # Regular character - insert at cursor (including space)
                set before [string range $inputBuffer 0 [expr {$cursorPos - 1}]]
                set after [string range $inputBuffer $cursorPos end]
                set inputBuffer "$before$key$after"
                incr cursorPos
                set statusMsg "Ready to accept input..."
            }
            
            if {$needsRedraw && $running} {
                drawUI $inputBuffer $cursorPos $history $statusMsg
            }
        }
    }
}

ratatui::cleanup
puts "\nText Input Example Complete"
puts "You submitted [llength $history] entries:"
foreach entry $history {
    puts "  - $entry"
}
