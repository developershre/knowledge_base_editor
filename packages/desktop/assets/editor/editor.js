(function () {
  "use strict";

  const instances = new Map();

  function getCM() {
    if (!window.CM6) {
      throw new Error("CodeMirror 6 bundle (window.CM6) is not loaded.");
    }
    return window.CM6;
  }

  function createMarkdownHighlight(CM) {
    const { HighlightStyle, syntaxHighlighting, tags } = CM;
    return syntaxHighlighting(
      HighlightStyle.define([
        { tag: tags.heading1, class: "cm-md-h1" },
        { tag: tags.heading2, class: "cm-md-h2" },
        { tag: tags.heading3, class: "cm-md-h3" },
        { tag: [tags.heading4, tags.heading5, tags.heading6], class: "cm-md-h4" },
        { tag: tags.strong, class: "cm-md-strong" },
        { tag: tags.emphasis, class: "cm-md-em" },
        { tag: tags.strikethrough, class: "cm-md-strike" },
        { tag: tags.monospace, class: "cm-md-code" },
        { tag: tags.link, class: "cm-md-link" },
        { tag: tags.url, class: "cm-md-url" },
        { tag: tags.quote, class: "cm-md-quote" },
        { tag: tags.list, class: "cm-md-list" },
        { tag: tags.meta, class: "cm-md-meta" },
        { tag: tags.processingInstruction, class: "cm-md-meta" },
        { tag: tags.contentSeparator, class: "cm-md-hr" },
      ])
    );
  }

  function applyThemeStyles(host, config) {
    if (!host) return;
    if (config && config.font_size) {
      host.style.setProperty("--cm-font-size", config.font_size + "px");
    }
    if (config && config.line_height) {
      host.style.setProperty("--cm-line-height", String(config.line_height));
    }
  }

  function initializeEditor(options, emit) {
    const CM = getCM();
    const {
      Annotation,
      Compartment,
      EditorState,
      EditorView,
      drawSelection,
      dropCursor,
      highlightActiveLine,
      highlightActiveLineGutter,
      keymap,
      lineNumbers,
      placeholder,
      defaultKeymap,
      history,
      historyKeymap,
      indentWithTab,
      markdown,
      markdownLanguage,
      bracketMatching,
      indentOnInput,
    } = CM;

    const id = options.id;
    if (instances.has(id)) {
      destroyEditor(id);
    }

    const host = document.getElementById(id);
    if (!host) {
      emit({ type: "Error", message: "Editor host element not found: " + id });
      return;
    }

    host.innerHTML = "";
    const config = options.config || {};
    applyThemeStyles(host, config);
    host.dataset.theme = options.theme === "light" ? "light" : "dark";
    host.dataset.mode = options.mode || "Source";

    const externalSync = Annotation.define();
    const readOnlyCompartment = new Compartment();
    const lineWrapCompartment = new Compartment();
    const lineNumbersCompartment = new Compartment();

    let debounceTimer = null;
    let pendingContent = null;

    const flushPending = (view) => {
      if (debounceTimer !== null) {
        clearTimeout(debounceTimer);
        debounceTimer = null;
      }
      if (pendingContent !== null) {
        const text = pendingContent;
        pendingContent = null;
        emit({ type: "ContentChanged", content: text });
      }
    };

    const updateListener = EditorView.updateListener.of((update) => {
      if (update.docChanged) {
        const isExternal = update.transactions.some((tr) => tr.annotation(externalSync));
        if (!isExternal) {
          pendingContent = update.state.doc.toString();
          if (debounceTimer !== null) {
            clearTimeout(debounceTimer);
          }
          debounceTimer = setTimeout(() => {
            debounceTimer = null;
            if (pendingContent !== null) {
              const text = pendingContent;
              pendingContent = null;
              emit({ type: "ContentChanged", content: text });
            }
          }, 120);
        }
      }

      if (update.selectionSet || update.docChanged) {
        const sel = update.state.selection.main;
        const lineObj = update.state.doc.lineAt(sel.head);
        emit({
          type: "CursorMoved",
          line: lineObj.number,
          column: sel.head - lineObj.from + 1,
          selection_from: sel.from,
          selection_to: sel.to,
        });
      }

      if (update.focusChanged) {
        emit({ type: update.view.hasFocus ? "EditorFocused" : "EditorBlurred" });
      }
    });

    const extensions = [
      history(),
      drawSelection(),
      dropCursor(),
      indentOnInput(),
      bracketMatching(),
      highlightActiveLine(),
      highlightActiveLineGutter(),
      markdown({ base: markdownLanguage }),
      createMarkdownHighlight(CM),
      placeholder("Start writing Markdown..."),
      keymap.of([indentWithTab, ...defaultKeymap, ...historyKeymap]),
      readOnlyCompartment.of(EditorState.readOnly.of(Boolean(options.readOnly))),
      lineWrapCompartment.of(
        config.line_wrapping === false ? [] : EditorView.lineWrapping
      ),
      lineNumbersCompartment.of(config.show_line_numbers ? lineNumbers() : []),
      EditorView.contentAttributes.of({
        spellcheck: config.spellcheck ? "true" : "false",
      }),
      updateListener,
    ];

    const state = EditorState.create({
      doc: options.content || "",
      extensions,
    });

    const view = new EditorView({
      state,
      parent: host,
    });

    instances.set(id, {
      view,
      host,
      externalSync,
      readOnlyCompartment,
      lineWrapCompartment,
      lineNumbersCompartment,
      flushPending,
      CM,
    });

    const sel = view.state.selection.main;
    const lineObj = view.state.doc.lineAt(sel.head);
    emit({
      type: "EditorReady",
      line: lineObj.number,
      column: sel.head - lineObj.from + 1,
    });
  }

  function setContent(id, content) {
    const inst = instances.get(id);
    if (!inst) return;
    const current = inst.view.state.doc.toString();
    if (current === content) return;

    const head = Math.min(inst.view.state.selection.main.head, content.length);
    inst.view.dispatch({
      changes: { from: 0, to: current.length, insert: content },
      selection: { anchor: head },
      annotations: inst.externalSync.of(true),
    });
  }

  function getContent(id) {
    const inst = instances.get(id);
    return inst ? inst.view.state.doc.toString() : "";
  }

  function setMode(id, mode) {
    const inst = instances.get(id);
    if (!inst) return;
    inst.host.dataset.mode = mode || "Source";
  }

  function setTheme(id, theme) {
    const inst = instances.get(id);
    if (!inst) return;
    inst.host.dataset.theme = theme === "light" ? "light" : "dark";
  }

  function setConfig(id, config) {
    const inst = instances.get(id);
    if (!inst || !config) return;
    applyThemeStyles(inst.host, config);
    const { EditorView, lineNumbers } = inst.CM;
    inst.view.dispatch({
      effects: [
        inst.lineWrapCompartment.reconfigure(
          config.line_wrapping === false ? [] : EditorView.lineWrapping
        ),
        inst.lineNumbersCompartment.reconfigure(
          config.show_line_numbers ? lineNumbers() : []
        ),
      ],
    });
  }

  function setReadOnly(id, readOnly) {
    const inst = instances.get(id);
    if (!inst) return;
    const { EditorState } = inst.CM;
    inst.view.dispatch({
      effects: inst.readOnlyCompartment.reconfigure(
        EditorState.readOnly.of(Boolean(readOnly))
      ),
    });
  }

  function executeCommand(id, cmd) {
    const inst = instances.get(id);
    if (!inst || !cmd) return;
    const { undo, redo } = inst.CM;
    switch (cmd.type) {
      case "Undo":
        undo(inst.view);
        inst.view.focus();
        break;
      case "Redo":
        redo(inst.view);
        inst.view.focus();
        break;
      case "Focus":
        inst.view.focus();
        break;
      default:
        break;
    }
  }

  function destroyEditor(id) {
    const inst = instances.get(id);
    if (!inst) return;
    inst.flushPending(inst.view);
    inst.view.destroy();
    instances.delete(id);
  }

  window.MindVaultEditor = {
    initializeEditor,
    setContent,
    getContent,
    setMode,
    setTheme,
    setConfig,
    executeCommand,
    setReadOnly,
    destroyEditor,
  };
})();
