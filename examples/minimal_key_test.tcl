set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

# Show initial message
ratatui::paragraph "Press 'q' to quit\nWaiting for first key..." "Test" center

# Wait for first key without polling loop
set key [ratatui::wait_key]

if {$key != ""} {
    ratatui::clear
    set hexKey [binary encode hex [encoding convertto utf-8 $key]]
    ratatui::paragraph "First key received: '$key'\nHex: $hexKey\n\nPress 'q' to quit" "Key Received" center
    
    # Now wait for 'q'
    while {1} {
        set key [ratatui::wait_key]
        if {$key == "q"} {
            break
        }
        if {$key == "Esc"} {
            break
        }
        
        ratatui::clear
        set hexKey [binary encode hex [encoding convertto utf-8 $key]]
        ratatui::paragraph "Key: '$key'\nHex: $hexKey\n\nPress 'q' to quit" "Key Received" center
    }
}

ratatui::cleanup

puts "Test complete"

