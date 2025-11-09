set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Starting keyboard input test..."
flush stdout

ratatui::init

set done 0
set keyCount 0
set lastKey ""

# Initial display - show it once
ratatui::paragraph "Keyboard Input Test\n\nPress any key to see it displayed.\nPress 'q' to quit.\nPress 'Esc' to quit." "Keyboard Input" center

# Main loop - use longer timeout to prevent rapid polling
# Only update display when we get a NEW key
while {!$done} {
    # Poll with 250ms timeout
    set key [ratatui::poll_key 250]
    
    # Only process if we got a key AND it's different from the last one
    if {$key != "" && $key != $lastKey} {
        set lastKey $key
        incr keyCount
        
        # Check for exit conditions - use exact string comparison
        if {$key eq "q"} {
            set done 1
            break
        }
        if {$key eq "Esc"} {
            set done 1
            break
        }
        if {$key eq "Ctrl+C"} {
            set done 1
            break
        }
        
        # Only update display when we get a valid, new key
        # This prevents rapid flashing
        ratatui::clear
        set msg "Key #$keyCount: '$key'\n\nPress any key to continue.\nPress 'q' or 'Esc' to quit."
        ratatui::paragraph $msg "Keyboard Input" center
    }
}

ratatui::cleanup

puts "Keyboard input test complete! Total keys pressed: $keyCount"

