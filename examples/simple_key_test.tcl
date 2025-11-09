set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Initializing..."
ratatui::init

puts "Displaying initial screen..."
ratatui::paragraph "Press 'q' to quit\nPress any key and it will be shown below" "Key Test" center

set done 0
set keyCount 0

while {!$done} {
    # Poll with 500ms timeout to reduce CPU usage
    set key [ratatui::poll_key 500]
    
    if {$key != ""} {
        incr keyCount
        
        # Debug: show what we got
        set keyLen [string length $key]
        set keyBytes [binary encode hex [encoding convertto utf-8 $key]]
        
        # Check exit conditions
        if {$key == "q"} {
            set done 1
            break
        }
        if {$key == "Esc"} {
            set done 1
            break
        }
        if {$key == "Ctrl+C"} {
            set done 1
            break
        }
        
        # Update display - only when we get a valid key
        ratatui::clear
        set msg "Key #$keyCount: '$key'\nLength: $keyLen\nBytes: $keyBytes\n\nPress 'q' to quit"
        ratatui::paragraph $msg "Key Test" center
    }
}

ratatui::cleanup

puts "Test complete. Keys pressed: $keyCount"

