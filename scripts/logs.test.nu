use std/assert

const SCRIPT = path self | path dirname | path join logs.nu

def fixture []: nothing -> path {
    let root = mktemp --directory
    mkdir ($root | path join github-settings)
    $root
}

def test-show []: nothing -> nothing {
    let root = fixture
    let entry = {
        timestamp: '2026-01-01T00:00:00Z'
        target: 'github_settings::core::push'
        span: {process: 123}
        fields: {message: 'request failed', key: 'actions'}
    }
    $entry | to json --raw | save ($root | path join github-settings errors.jsonl)
    let result = with-env {XDG_STATE_HOME: $root} {
        ^nu $SCRIPT show | complete
    }
    assert equal $result.exit_code 0 $result.stderr
    assert equal ($result.stdout | from yaml) [{
        timestamp: $entry.timestamp
        process: 123
        target: $entry.target
        message: 'request failed'
        key: 'actions'
    }]
    rm --recursive $root
}

def test-home-path []: nothing -> nothing {
    let root = mktemp --directory
    let state = $root | path join .local state github-settings
    mkdir $state
    let file = $state | path join errors.jsonl
    'fixture' | save $file
    with-env {HOME: $root, XDG_STATE_HOME: ''} {
        ^nu $SCRIPT clean
    }
    assert not ($file | path exists)
    rm --recursive $root
}

def test-clean []: nothing -> nothing {
    let root = fixture
    let file = $root | path join github-settings errors.jsonl
    'fixture' | save $file
    with-env {XDG_STATE_HOME: $root} {
        ^nu $SCRIPT clean
        ^nu $SCRIPT clean
    }
    assert not ($file | path exists)
    rm --recursive $root
}

def test-show-invalid-json []: nothing -> nothing {
    let root = fixture
    'invalid json' | save ($root | path join github-settings errors.jsonl)
    let result = with-env {XDG_STATE_HOME: $root} {
        ^nu $SCRIPT show | complete
    }
    assert not equal $result.exit_code 0
    assert not equal $result.stderr ''
    rm --recursive $root
}
