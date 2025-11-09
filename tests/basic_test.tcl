set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

if {[catch {package require ratatui} err]} {
    puts stderr "Error loading ratatui package: $err"
    exit 1
}

puts "Testing Ratatui TCL extension..."

if {[catch {ratatui::init} err]} {
    puts stderr "Error initializing: $err"
    exit 1
}

puts "Terminal initialized"

if {[catch {ratatui::draw "Hello from Ratatui TCL!\n\nThis is a test of the basic functionality."} err]} {
    puts stderr "Error drawing: $err"
    catch {ratatui::cleanup}
    exit 1
}

puts "Text drawn successfully - check your terminal"

if {[catch {ratatui::render} err]} {
    puts stderr "Error rendering: $err"
    catch {ratatui::cleanup}
    exit 1
}

puts "Block rendered successfully"

if {[catch {ratatui::cleanup} err]} {
    puts stderr "Error cleaning up: $err"
    exit 1
}

puts "Terminal cleaned up"
puts "All tests passed!"

