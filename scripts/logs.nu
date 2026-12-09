def main []: nothing -> string {
    help main
}

def log-path []: nothing -> path {
    let state = if ($env.XDG_STATE_HOME? | is-not-empty) {
        $env.XDG_STATE_HOME
    } else {
        $env.HOME | path join .local state
    }
    $state | path join github-settings errors.jsonl
}

def "main show" []: nothing -> string {
    (open --raw (log-path)
        | from json --objects
        | each {|entry|
            {
                timestamp: $entry.timestamp
                process: $entry.span?.process?
                target: $entry.target
            } | merge $entry.fields
        }
        | to yaml)
}

def "main clean" []: nothing -> nothing {
    rm --force (log-path)
}
