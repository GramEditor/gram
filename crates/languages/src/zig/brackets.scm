("(" @open
  ")"
  @close)

("[" @open
  "]"
  @close)

("{" @open
  "}"
  @close)

(("\"" @open
  "\""
  @close)
 (#set! rainbow.exclude))

(payload
  "|"
  @open
  "|"
  @close)

(("'" @open
  "'"
  @close)
 (#set! rainbow.exclude))
