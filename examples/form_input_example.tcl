#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Form Input Example"
puts "Fill out a multi-field form"
puts ""

ratatui::init

set running 1

# Form fields
set fields [list "Name" "Email" "Message"]
set values [dict create "Name" "" "Email" "" "Message" ""]
set currentField 0
set submissions [list]

proc drawForm {fields values currentField submissions} {
    set msg "User Registration Form\n"
    append msg "======================\n\n"
    
    # Display each field
    set fieldNum 0
    foreach field $fields {
        set value [dict get $values $field]
        
        if {$fieldNum == $currentField} {
            # Current field - show with cursor
            append msg "→ $field: $value\_\n"
        } else {
            append msg "  $field: $value\n"
        }
        incr fieldNum
    }
    
    append msg "\n"
    append msg "Previous Submissions:\n"
    append msg "--------------------\n"
    
    if {[llength $submissions] == 0} {
        append msg "(none yet)\n"
    } else {
        set count 1
        foreach sub $submissions {
            append msg "\n$count. "
            foreach field $fields {
                set val [dict get $sub $field]
                append msg "$field: $val  "
            }
            append msg "\n"
            incr count
        }
    }
    
    append msg "\n"
    append msg "Controls:\n"
    append msg "---------\n"
    append msg "Type to enter text\n"
    append msg "Tab/Down - Next field\n"
    append msg "Shift+Tab/Up - Previous field\n"
    append msg "Enter on last field - Submit form\n"
    append msg "Ctrl+C - Exit"
    
    ratatui::paragraph $msg "Form Input" left
}

# Initial draw
drawForm $fields $values $currentField $submissions

while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        set parts [split $event "|"]
        if {[lindex $parts 0] eq "key"} {
            set key [lindex $parts 1]
            set currentFieldName [lindex $fields $currentField]
            
            if {$key eq "Tab" || $key eq "Down"} {
                # Move to next field
                set currentField [expr {($currentField + 1) % [llength $fields]}]
                drawForm $fields $values $currentField $submissions
                
            } elseif {$key eq "Shift+Tab" || $key eq "Up"} {
                # Move to previous field
                set currentField [expr {($currentField - 1 + [llength $fields]) % [llength $fields]}]
                drawForm $fields $values $currentField $submissions
                
            } elseif {$key eq "Enter"} {
                # If on last field, submit the form
                if {$currentField == [expr {[llength $fields] - 1}]} {
                    # Check if all fields are filled
                    set allFilled 1
                    foreach field $fields {
                        if {[dict get $values $field] eq ""} {
                            set allFilled 0
                            break
                        }
                    }
                    
                    if {$allFilled} {
                        # Submit the form
                        lappend submissions $values
                        
                        # Reset form
                        set values [dict create]
                        foreach field $fields {
                            dict set values $field ""
                        }
                        set currentField 0
                        drawForm $fields $values $currentField $submissions
                    }
                } else {
                    # Move to next field
                    set currentField [expr {($currentField + 1) % [llength $fields]}]
                    drawForm $fields $values $currentField $submissions
                }
                
            } elseif {$key eq "Backspace"} {
                # Remove last character from current field
                set currentValue [dict get $values $currentFieldName]
                if {[string length $currentValue] > 0} {
                    dict set values $currentFieldName [string range $currentValue 0 end-1]
                    drawForm $fields $values $currentField $submissions
                }
                
            } elseif {$key eq "Ctrl+c"} {
                set running 0
                
            } elseif {$key eq " " || [string length $key] == 1} {
                # Add character to current field (including space)
                set currentValue [dict get $values $currentFieldName]
                dict set values $currentFieldName "$currentValue$key"
                drawForm $fields $values $currentField $submissions
            }
        }
    }
}

ratatui::cleanup
puts "\nForm submissions: [llength $submissions]"
foreach sub $submissions {
    puts "\n---"
    foreach field $fields {
        puts "$field: [dict get $sub $field]"
    }
}
