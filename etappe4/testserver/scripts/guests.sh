#!/usr/bin/env bash
# The guest list, one guest per line. Sourced by testserver.sh.

ACCOUNT_SERVICE="${ACCOUNT_SERVICE:-https://api.mojang.com/users/profiles/minecraft}"
LOOKUP_SECONDS=10
LOOKUP_ATTEMPTS=3

list_guests() {
    [[ -f "$GUEST_FILE" ]] || return 0
    sed -n 's/.*"name": *"\([^"]*\)".*/\1/p' "$GUEST_FILE"
}

# Prints the id of a Minecraft account with dashes. Mojang sometimes refuses the first question.
find_account() {
    local id
    id="$(curl --silent --fail --max-time "$LOOKUP_SECONDS" --retry "$LOOKUP_ATTEMPTS" \
        "$ACCOUNT_SERVICE/$1" | tr -d ' \n' | sed -n 's/.*"id":"\([0-9a-f]\{32\}\)".*/\1/p')"
    [[ -n "$id" ]] || return 1
    echo "${id:0:8}-${id:8:4}-${id:12:4}-${id:16:4}-${id:20}"
}

entries_without() {
    [[ -f "$GUEST_FILE" ]] || return 0
    grep '"uuid"' "$GUEST_FILE" | grep -iv "\"name\": \"$1\"" | sed 's/,$//' || true
}

# Reads one entry per line. Keeps the file itself, because both levels link to it.
write_guests() {
    local entries
    entries="$(sed '/^$/d' | sed '$!s/$/,/')"
    printf '[\n%s\n]\n' "$entries" > "$GUEST_FILE"
}

require_name() {
    [[ "$1" =~ ^[A-Za-z0-9_]{1,16}$ ]] || fail "$1 is not a Minecraft name"
}

invite() {
    local id entries
    require_name "$1"
    id="$(find_account "$1")" || fail "$1 was not found. Is the name right, and is Mojang reachable?"
    entries="$(entries_without "$1")"
    printf '%s\n  {"uuid": "%s", "name": "%s"}\n' "$entries" "$id" "$1" | write_guests
    echo "invited: $1"
}

uninvite() {
    local entries
    require_name "$1"
    list_guests | grep -iqx "$1" || fail "$1 is not a guest"
    entries="$(entries_without "$1")"
    write_guests <<< "$entries"
    echo "no longer invited: $1"
}
