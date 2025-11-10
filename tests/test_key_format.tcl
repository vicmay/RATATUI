#!/usr/bin/env tclsh

puts "=== Testing Key Format Detection ==="
puts ""

# Test what TCL sees for different key strings
set testKeys [list \
    " " \
    "a" \
    "Ctrl+c" \
    "Ctrl+C" \
    "Enter" \
    "Backspace" \
]

foreach key $testKeys {
    puts "Key: '$key'"
    puts "  Length: [string length $key]"
    puts "  Hex: [binary encode hex [encoding convertto utf-8 $key]]"
    puts "  Is space? [expr {$key eq " "}]"
    puts "  Is Ctrl+c? [expr {$key eq "Ctrl+c"}]"
    puts "  Is Ctrl+C? [expr {$key eq "Ctrl+C"}]"
    puts "  Length==1? [expr {[string length $key] == 1}]"
    puts "  Space OR len==1? [expr {$key eq " " || [string length $key] == 1}]"
    puts ""
}

puts "=== Key Detection Logic Test ==="
puts ""

# Simulate what happens in the input loop
proc testKeyDetection {key} {
    if {$key eq "Enter"} {
        return "SUBMIT"
    } elseif {$key eq "Backspace"} {
        return "DELETE"
    } elseif {$key eq "Ctrl+c"} {
        return "EXIT"
    } elseif {$key eq " " || [string length $key] == 1} {
        return "ADD_CHAR"
    } else {
        return "IGNORE"
    }
}

foreach key $testKeys {
    set action [testKeyDetection $key]
    puts "Key '$key' -> Action: $action"
}
