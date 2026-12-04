; Tag unit tests
((test_declaration
    (string
      (string_content)
      @name
      @ZIG_TEST_NAME))
  @run
  (#set! tag zig-test))

; Tag main
((function_declaration
    name:
    (identifier)
    @_name)
  @run
  (#match? @_name "main")
  (#set! tag zig-build-run)
  (#set! tag zig-run))

((test_declaration
  (identifier) @name @ZIG_DOCTEST_NAME) @run
  (#set! tag zig-doc-test))
