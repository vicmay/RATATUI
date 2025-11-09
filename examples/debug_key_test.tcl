set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Debug keyboard test - press a few keys, then 'q' to quit"
flush stdout

ratatui::init

set keyCount 0

ratatui::clear
ratatui::paragraph "Debug Test\n\nPress keys one at a time.\nPress 'q' to quit." "Debug" center

while {true} {
    set key [ratatui::poll_key 500]
    
    if {$key != ""} {
        incr keyCount
        
        # Show raw key data
        set keyBytes [encoding convertto utf-8 $key]
        set hexBytes ""
        foreach byte [split $keyBytes ""] {
            append hexBytes [format "%02x " [scan $byte %c]]
        }
        
        ratatui::clear
        set msg "Key #$keyCount\nKey: '$key'\nLength: [string length $key]\nHex: $hexBytes\n\nPress 'q' to quit."
        ratatui::paragraph $msg "Debug" center
        
        if {$key eq "q"} {
            break
        }
    }
}

ratatui::cleanup
puts "Test complete. Total keys: $keyCount"

