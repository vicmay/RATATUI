set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

set todoItems [list \
    "Complete project documentation" \
    "Review code changes" \
    "Write unit tests" \
    "Deploy to staging" \
    "Monitor performance metrics"]

ratatui::list $todoItems "TODO List"

after 5000

ratatui::cleanup

