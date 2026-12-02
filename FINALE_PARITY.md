# Finale 27.4.1 parity audit

Audit date: 20 October 2026. The comparison target is **Finale 27.4.1**, the
December 2023 release identified by MakeMusic's
[version history](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Finale-Versions.htm).
This is a functional compatibility checklist, not a claim that Encore has
already reached parity. The modern Encore interface remains the intended UI.

The starting point is Encore 0.5, commit `55f2cc0`; the tables also incorporate
the Encore 0.6–0.13 implementation passes recorded below. Source evidence was inspected
in `src/model.rs`, `src/app.rs`, `src/engraving.rs`, `src/export.rs`,
`src/audio.rs`, `src/sampled.rs`, `src/synth.rs`, and the three format readers.
Changes made after that commit must pass the acceptance checks below before a
row becomes complete. Importing, displaying, editing, saving and playing a
feature are separate obligations: storing a field alone does not complete it.

**Complete** means the stated narrow capability exists end to end; **Partial**
means only a subset works; **Missing** means the workflow is absent;
**Unverified** means it has not been exercised on the necessary platform.
Most rows remain open. There is deliberately no percentage based on counting
rows: a VST host and a keyboard command are very different amounts of work.

## Notation and engraving

Measured tremolos follow the public [Finale tremolo workflow](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Tremolos.htm) and [MusicXML tremolo duration/mark rules](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/tremolo/). Encore uses deterministic measured attacks; a string tremolo patch is a separate technique selection. Fermata timing remains deferred.

The reference includes [independent layers and voices](https://usermanuals.finalemusic.com/FinaleMac/Content/Finale/sub-select-layer.htm),
[tuplets](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Tuplets.htm),
[expressions](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Expressions.htm),
[Smart Shapes](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/menu-smart-shape.htm),
and [Special Tools](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Special_Tools_Palette.htm).
The statuses describe the current implementation, with remaining constraints
stated explicitly. Native platform qualification remains separate from local
Linux verification.

| Capability | Status | Evidence and work remaining |
| --- | --- | --- |
| Pitched notes, simultaneous chord tones and explicit rests | Complete | Native events, editor, vector engraving and all exporters. Subject to documented size limits. |
| Full duration range, augmentation and tied overflow | Partial | Breve through 128th now reaches engraving/interchange/audio. One dot is supported where exact on the tick grid. Repeated dots and automatic splitting/rebar remain open. |
| Tuplets, nested tuplets and custom ratios | Partial | Exact actual:normal ratios and basic grouping, triplet entry and inspector ratios. Fractional-grid, nested, mixed-value and cross-bar groups remain open. |
| Grace notes, slashed/unslashed groups and playback | Partial | Editable before/after groups retain pitches/chords, values, dots, beam choices, size, slash, principal connector and bounded borrowed-time playback across native, linked parts and MusicXML. MuseScore imports before/after groups and pickups. Ordinary-entry conversion/rebar shortcuts, grace-specific lyric/articulation/tuplet/tie structures and inserted global make-time remain open. |
| Four independent layers, each with two voices | Complete | Eight independent rhythmic lanes now retain source identity across entry/navigation, voice-local annotations, vector engraving, native persistence, linked parts, MusicXML, MIDI and both audio engines. Secondary launch points separate beam groups. This row covers basic polyphony; advanced layer policies and cross-voice/cross-staff notation remain tracked separately. |
| Per-pitch chord spelling and independent ties | Partial | Active chord tones now have exact tie subsets, enharmonic respelling and editable tie direction, preserved by native/event-region clipboard, linked transposition, MusicXML and performed playback. Arbitrary continuation controls, tie curvature and complete cross-voice ties remain open. |
| Clefs and clef changes | Partial | Treble, bass, alto, tenor, soprano, mezzo-soprano, baritone and treble 8vb/8va and bass 8vb clefs. Clefs can change at the barline or at any beat inside a measure on each staff (Notation → Clef change…). Barline changes are drawn small before the barline (the courtesy clef at a system end); mid-bar changes are drawn small before their note with room reserved. Note placement, key signatures (conventional tenor sharps), mouse entry, structural edits, linked parts, MusicXML import/export (including octave changes) and MuseScore import follow every change. Percussion and tablature clefs remain separate. |
| Keys and key changes | Partial | Regional key signatures start at any measure and apply to every pitched staff: Notation → Key change…, cancelling naturals inside a system, the new key at each system start, measure-aware accidentals, entry spelling, diatonic transposition and ornaments, written-part transposition, insert/delete remapping, MusicXML/MuseScore/MIDI import and MusicXML/MIDI export. Mid-measure and per-staff (independent) keys, explicit cancellation options, minor-mode naming and custom/nonlinear keys remain open. |
| Meter and meter changes | Partial | Time signatures (1–32 beats, power-of-two denominators through 128) can change at any measure (Notation → Time signature change…). Bar lengths, playback, tempo maps, repeats, entry, clipboard, MusicXML/MuseScore/MIDI import and MusicXML/MIDI export follow each bar's meter; changes that would strand notes are refused. Courtesy time signatures at system ends, compound-meter rest grouping, pickup measures, additive/composite, independent and display-only meters remain open. |
| Accidental display policies | Partial | Per-pitch automatic, forced, hidden, courtesy and parenthesized displays are editable, engraved and retained through native/MusicXML and linked transposition. Regional accidental policies and complete cross-layer/cross-bar rules remain open. |
| Stem, beam, flag and rest placement | Partial | Anchored stem direction/hiding, beam break/join/flat overrides, head shapes and cue sizing accompany automatic engraving. Manual lengths, arbitrary beam angles/hooks and rest offsets remain open. |
| Cross-staff notation and beaming | Missing | No source/destination staff relationship for notes or beams. |
| Dynamics and articulations | Partial | Velocity-derived dynamics, legacy staccato, accent, marcato, tenuto and staccatissimo now have editable marks, vector glyphs and playback. Custom marking definitions, fermata timing, ornaments and complete placement/performance rules remain open. |
| Slurs and phrase curves | Partial | Entry-anchored phrases now cross voices/layers on one staff, with solid/dashed/dotted styling, dash/gap lengths, editable endpoint offsets and asymmetric normalized controls; vector continuations and source handles span systems/pages. Native and Encore MusicXML round trips retain manual curves, standard line styles interchange, and MuseScore voice endpoints/styles import. Reset restores automatic shaping without changing style. Cross-staff/beat-attached curves, wavy lines, independent fragment controls and complete automatic collision profiles remain open. |
| Hairpins, octave lines, pedal, trills, glissandi and custom lines | Partial | Editable native/vector/MusicXML spans now cover crescendo/diminuendo, ±1–3 octave display, damper/sostenuto, explicit-interval trills and consecutive-note chromatic glissandi; supported basic MuseScore spanners import. Held-note CC11 swells, pedal holds and discrete ornaments share audio/MIDI scheduling. Niente/custom line styles, partial/soft pedal, automatic trill neighbors, continuous slides and harp/diatonic glissandi remain open. |
| Tremolos, measured repeats and ornaments | Partial | Explicit-interval trills, key-aware or explicit turns/inverted turns, lower/upper mordents and up/down chord rolls share native notation, vector marks, interchange and all three performed backends. Non-arpeggiate is supported. A recognized string tremolo Technique selects GM tremolo strings. Measured 1–8-stroke single-note/chord rolls now preserve written dots/tuplets; bounded two-principal rolls alternate consecutive equal undotted non-tuplet stored quarters/halves, display doubled values, and retain tokens on percussion staves. Grace borrowing precedes pulse expansion; all three backends and repeat visits share the same plan. Native/standard MusicXML and basic MuseScore single-roll import are supported. Paired ties/internal grace groups and conflicting played ornaments/trill/gliss lines are rejected; sub-tick or over-two-million-pitch expansions fail explicitly. Unmeasured/buzz rolls, MuseScore paired rolls, broader paired rhythms, one/two-bar repeat signs, fermata timing and long/accelerating/custom ornament rules remain open. |
| Repeat barlines, endings, D.C./D.S., coda and Fine | Partial | Inclusive repeat regions support nested noncrossing repeats, 2–16 passes, contiguous numbered endings, vector barlines/voltas and bounded performed audio/MIDI. D.C./D.S., al Fine/al Coda, unique segno/coda targets and optional repeat replay use the same traversal, MusicXML import/export and MuseScore import. Custom labels with multiple targets, per-pass/custom conditional jumps, within-measure navigation, manual bracket placement and direct MUSX repeat import remain open. |
| Lyrics | Partial | Numbered verses/choruses/sections, atomic syllable typing/assignment, hyphens, melismas and elisions, adjustable baselines, lyric-aware spacing and vector continuations; native and MusicXML preservation and MuseScore import. Rich typography, above-staff underlay, verse-number alignment and Finale’s full Lyrics window/metatools remain open. |
| Chord symbols and fretboards | Partial | Free-beat letter-name chords support standard triads, sevenths/extensions, altered/add/omit degrees, alternate basses, N.C., eight stack slots and per-symbol printing/playback. Original vector fretboards have bounded guitar suggestions, 4–12 custom strings, open/muted stops, fingering, barres and known/unknown tunings. Native/MusicXML harmony/frame interchange, linked transposition and regional editing retain the supported semantics. Finale suffix/fretboard libraries, MIDI analysis/learned chords, numeric/Roman naming and arbitrary suffix typography remain open. |
| Guitar tablature, bends, slides and tuning | Partial | Editable chord diagrams retain explicit string tunings and frets; tablature staves, automatic standard/tab conversion, bends and continuous slides remain open. |
| Unpitched percussion layouts and drum maps | Partial | One/five-line unpitched staves have stable named sound IDs, independent positions/vector heads/output keys, exact sampled kit selection and native/MusicXML/MuseScore/MIDI support. Entry, parts, ties/grace and clipboard preserve sound identities. Duration-specific/custom glyphs, regional maps, input maps, reusable libraries and Finale device/library import remain open. |
| Staff styles, cutaway, slash/rhythmic notation and repeats | Missing | Percussion supports one/five-line presentation, but regional staff-style definitions and cutaway/slash/rhythmic workflows remain absent. |
| Cue notes, ossia, note sizes and custom noteheads | Partial | Per-entry 40–200% head sizing, six original vector notehead shapes and hidden entries are editable and persistent, with native/MusicXML preservation. These are visual controls; automatic cue extraction, ossia staffs and arbitrary glyph selection remain open. |
| Rehearsal marks and expressive/technique text | Partial | Beat-anchored dynamics, expressive text, technique text and boxed rehearsal marks have staff/system scope, offsets, native persistence, MusicXML preservation and basic MuseScore import. Text typography, automatic rehearsal sequencing, category/library editors, marking metatools and automatic instrument-technique switching remain open. |
| Music fonts and symbol selection | Missing | Original vector symbols; no user-selectable SMuFL music font, metadata or arbitrary symbol browser. |
| Custom shapes, rich text and embedded graphics | Missing | No general shape designer, page/measure text blocks or graphic placement. |

Additional references: [lyrics](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Lyrics.htm),
[chord entry](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/menu-chord.htm),
[tablature](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Tablature.htm),
[staff styles](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/ht-staff-styles.htm),
[keys](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Key_signatures.htm),
[meters](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Time_signatures.htm),
and [Finale 27 font changes](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/What_s_new.htm).

## Editing, entry and keyboard behavior

Finale has distinct [Simple Entry](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Simple_Entry.htm),
[Speedy Entry](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Speedy_Entry.htm),
and [HyperScribe recording](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Recording_with_HyperScribe.htm)
workflows. A single blended shortcut map cannot reproduce their contextual
behavior. The official shortcut references are the
[Windows table](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Keyboard_Shortcuts_and_Special_Mouse_Clicks.htm)
and [macOS table](https://usermanuals.finalemusic.com/FinaleMac/Content/Finale/Keyboard_Shortcuts_and_Special_Mouse_Clicks.htm).
Linux should use the Windows convention by default.

| Capability | Status | Evidence and work remaining |
| --- | --- | --- |
| Mouse note/rest entry and chord addition | Partial | Click/Shift-click entry exists. Needs complete rhythm tools, insertion, repitch and drag constraints. |
| Simple Entry standard and laptop profiles | Partial | Laptop duration, pitch/chord, interval, rest, tie, accidental, stem/beam/display and common marking controls follow contextual mappings. Numeric keypad distinctions, standard profile, full tool behavior and metatools remain open. |
| Speedy Entry | Partial | Separate duration-triggered keyboard profile, pitch position and common editing commands. MIDI, Caps Lock pitch rows, insertion and complete frame behavior remain open. |
| MIDI keyboard step entry | Missing | No MIDI input device discovery, event stream or held-chord handling. |
| Real-time transcription | Missing | No recording, metronome/count-in, quantization, split-point or multi-voice transcription. |
| Selection and navigation | Partial | Whole-measure rectangles, measure stacks, visible linked-part source mapping, Select All and platform-specific range extension accompany single-event/cursor selection. Partial-measure/disjoint object selection and the full entry/chord navigation set remain open. |
| Cut, copy, paste and insert | Partial | Atomic event and whole-measure region clipboard workflows preserve supported attached annotations; region Replace, Empty Only and inserted measure stacks are available, with boundary-loss warnings. Filters, repeated paste, clip files and partial-measure/rhythmic shifting remain open. |
| Measure/staff structural editing | Partial | Insert/delete full-score measure stacks remap rhythmic anchors, repeats/endings, navigation, tempo, full-score layouts and each linked-part layout, with atomic dependency checks. Add/remove staves remain supported; staff reordering and general move/independent rhythmic ranges remain open. |
| Transposition, respelling and repitch | Partial | Regional chromatic, spelled fixed intervals and key-aware diatonic scale shifts preserve entry-specific tie/accidental mappings and reject range failures atomically. Regional key changes, advanced respelling policies and repitch-only mode remain open. |
| Undo/redo and change list | Partial | 100 snapshots, history dialog and platform-specific commands. Detailed operation labels and complete Finale history behavior remain open. |
| Metatools and customizable commands | Missing | No marking assignment/programming or user shortcut editor. |
| Utilities and arranging | Missing | Explode/implode, voice/layer transforms, rhythmic augmentation/diminution, rebar and SmartFind/Paint. |
| Scripting and notation plug-ins | Missing | No independent automation API, FinaleScript equivalent, JW/TGTools equivalents or Finale plug-in ABI. |
| Multiple documents/windows and templates | Missing | One editor document. No simultaneous score/part windows, setup wizard, reusable document styles or templates. |

### Shortcut implementation contract

The first compatible profile should be explicitly named **Finale Simple
Entry — Laptop**. A standard/keypad profile and Speedy mode remain separate
requirements. Preserve text-field editing and modal focus; musical commands
must not also fire while typing names, lyrics or search terms.

Laptop duration selection is `0`=128th, `1`=64th, `2`=32nd, `3`=16th,
`4`=eighth, `5`=quarter, `6`=half, `7`=whole, `8`=breve. `Alt` on Windows
or `Option` on macOS plus the digit changes a selected duration. `A–G` enters;
`Shift+A–G` adds a chord tone; `Enter` uses caret pitch; `Tab` or
`Shift+Enter` enters a rest. Arrows move diatonically; shifted vertical arrows
move an octave. `R` converts the selected entry; `Alt/Option+R` changes the
entry tool. `T` and `Shift+T` tie forward/backward. `.` edits dots;
`Shift+.` selects the dot tool. These commands require distinct caret and
selection semantics, rather than changing a shared pitch field.

In Speedy mode the duration digits insert or modify an entry. `0` exits its
frame. `Enter` adds a chord pitch; deleting one chord pitch differs from
deleting the event. Platform-specific staff/layer navigation must follow its
own official table. Accidentals, ties, tuplets, stems and beams also have
mode-specific bindings.

On Windows redo is `Ctrl+Y` and `Ctrl+Shift+Z` opens history. On macOS redo is
`Command+Shift+Z` and `Command+Y` opens history. Global command translation
is not sufficient for all notation commands. Verify each profile against the
platform table, including keypad distinctions, modifier precedence, held keys,
non-US layouts, and all supported marking metatools. Unsupported commands
must be listed as pending instead of silently invoking unrelated operations.

## Page layout, parts and output

The reference includes [page layout](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Page_layout.htm),
[linked parts](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Linked_Parts.htm),
[part page formats](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/db-page-format-for-parts.htm),
and [graphics](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/menu-graphics.htm).

| Capability | Status | Evidence and work remaining |
| --- | --- | --- |
| Vector full score and single-staff view | Complete | Common vector layout feeds screen, multipage PDF and SVG. This narrow capability is not a linked-parts implementation. |
| Full ensemble system layout | Partial | Automatic grouping follows saved physical page formats, margins, scaled staff size, lyrical/expression clearance and forced boundaries. Comprehensive collision avoidance for dense/custom engraving remains open. |
| Page size, margins, scaling and orientation | Partial | Full scores and linked parts save Letter/A4/Legal/Tabloid formats, portrait/landscape, editable margins and uniform 50–150% staff scale. Custom paper, mirrored margins, mixed per-staff sizes and complete page-format options remain open. |
| System breaks, locks and measure widths | Partial | Explicit system/page boundaries, visible/selected-system locks and per-measure width weights are editable and persistent. Locked membership is honored; internal beat-chart adjustments, drag layout tools, proportional absolute widths and complete collision resolution remain open. |
| Staff groups, brackets, braces and labels | Partial | Independent score/part definitions support nested/overlapping brackets, braces, lines and square symbols, full/abbreviated labels, endpoint offsets and separate/through/between barline policies. Source-aware projection/extraction and native/MusicXML/basic MuseScore support preserve visual groups. Regional scopes, custom bracket shapes, semantic multi-staff XML export, group-aware hiding and direct MUSX groups remain open. |
| Hide empty staves, multimeasure rests and staff spacing | Partial | Linked parts store extra staff spacing. Empty-staff hiding, multimeasure-rest ranges and per-system staff management remain pending. |
| Linked part definitions and voicing | Partial | Named stable definitions support individual/custom/multi-staff parts, piano grand-staff generation, source-linked editing and spelled written-pitch transpositions. Per-staff layer/voice masks, highest/lowest/ranked chord-tone selection, conditional multi-layer policies and self-contained extraction are implemented with exact source maps and documented metadata filtering. Per-part clefs and imported linked definitions remain pending. |
| Independent part formatting | Partial | Each part stores paper, orientation, margins, staff scale/gap, system membership, measure width weights and publication text. Per-item unlink/relink, visibility/position overrides and layout-copy workflows remain open. |
| Print and batch score/parts | Partial | Current part PDF/SVG and numbered batch linked-part PDFs use each part's written pitches and page format. Needs native print dialog, copies/ranges, print selection and detached editable extraction. |
| Publication metadata | Partial | Title/composer, linked-part names, copyright, left/center/right headers/footers and page numbering with title/composer/page tokens. Title pages, styled multiline text blocks, graphics and complete rich formatting remain open. |
| PDF naming and part titles | Partial | Linked-part pages and PDF/SVG names include the part name; batch files receive distinct numbered names. Needs configurable publication filename templates and saved-title conventions from 27.4.1. |
| Graphics export and placement | Partial | SVG/PDF export. Needs selection export, raster formats and embedded/linked graphic objects. |

## Playback, MIDI and libraries

The reference includes [Human Playback](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Human_Playback.htm),
[MIDI editing](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/tool-midi.htm),
[percussion maps](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/db-percussion-midi-map-editor.htm),
[VST/Audio Units](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/VSTAudio_Units.htm),
and [audio files](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Audio_Files.htm).

| Capability | Status | Evidence and work remaining |
| --- | --- | --- |
| Sampled GM instrument catalog | Complete | 128 melodic bank-0 programs through SF2; auditions and WAV share the engine. A GM catalog is not Garritan library compatibility. |
| Transport and mixer | Partial | Play/pause/stop, rendered-audio seeking, cursor-start playback, performed-bar loop ranges and selection-to-range controls accompany the playhead and mixer. Scrub, count-in, metronome and complete region/cue transport remain open. |
| Ties, dynamics and articulation playback | Partial | Independent pitch ties, explicit dynamics, sustained CC11 hairpins, slur overlap, grace timing, damper/sostenuto holds, trill/gliss note sequences and a small set of real GM technique changes share audio/MIDI scheduling. Per-pitch articulation, dynamic-layer crossfades and full instrument-specific interpretation remain open. |
| Tempo map and expressive timing | Partial | Beat-anchored tempo marks and linear-BPM accelerando/ritardando ramps share an analytic performed-tick/seconds map across repeats, audio, duration and playhead. MIDI emits bounded sampled tempo events; MusicXML preserves marks and dashes-delimited ramps, and MuseScore/MIDI tempo steps import. Curved ramps, MuseScore gradual-tempo spanners, swing, fermata timing and independent performance offsets remain open. |
| Repeat traversal | Partial | Shared bounded traversal performs nested bar repeats, alternate endings and conventional one-shot D.C./D.S./coda/Fine navigation in audio, MIDI, duration and playhead. Custom conditional pass programs, multiple named targets and complete Finale repeat assignments remain open. |
| Human Playback equivalent | Partial | A deterministic shared planner handles supported marks and exact pizzicato/arco/tremolo-string/muted-trumpet labels. Finale style interpretation, its full dictionary, instrument-specific behavior and custom library keyswitch rules remain open. |
| MIDI performance editor | Missing | No controller lanes, pitch bends, patch/bank changes, fine note timing or captured data. |
| External MIDI I/O | Missing | No device routing, MIDI Thru, input/output maps or sync. |
| Percussion playback | Partial | Exact bank-128 kit programs, independent output maps, merged voice choking, retrigger-safe note-offs and sampled auditions/WAV/MIDI are implemented. Missing maps/kits fail explicitly; non-GM key coverage depends on the bank. External device input maps, mid-score kits, per-layer sustained controllers and full performance rules remain open. |
| Multiple devices and instrument changes | Missing | One selected sample bank/backend; no score-time instrument/device routing. |
| VST2 Windows / Audio Units macOS host | Missing | No scanning, instantiation, editor windows, state, audio/MIDI routing or crash isolation. Native tests required. |
| Garritan/ARIA playback | Missing | Requires the user's licensed installed player and compatible host; proprietary assets are not bundled. |
| SFZ library definitions | Missing | A separate sampler format; support alone would not reproduce encrypted Garritan content. |
| Finale notation `.lib` libraries | Missing | No import of expressions, articulations, chord suffixes or document styles. These differ from audio libraries. |
| Audio track recording/import and synchronization | Missing | No recorded backing track, input capture or sync timeline. |
| Audio file output | Partial | 44.1 kHz stereo 16-bit WAV. Needs appropriate additional formats, region/part output and configurable rendering. |

An independent host or equivalent arranging tool can close a functional gap
without copying a proprietary implementation. Existing Finale notation
plug-ins cannot be assumed to load in a new application. See
[Finale plug-ins](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/def-plug-ins.htm),
[JW tools](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/sub-jw-tools.htm),
[ARIA SFZ behavior](https://usermanuals.garritan.com/ARIAPlayer/Content/sfz_libraries.htm),
and [Finale libraries](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/ht-libraries.htm).

## Interchange, reliability and platforms

| Capability | Status | Evidence and work remaining |
| --- | --- | --- |
| Native Encore persistence | Complete | Validated JSON, atomic saves, previous Encore files and dirty-document protection. |
| Direct Finale `.musx` reader | Partial | Basic EnigmaXML with four layer frames and a real 27.4.1 fixture. Documented controller/v2 branches now have bounded import with independent timing. Tuplets, grace structures and complete semantics/layout remain open. |
| Legacy Finale `.mus` and related templates | Missing | Actionable MusicXML conversion path only; no direct decoder. |
| Finale project writing | Missing | Native output is Encore JSON; no MUSX/MUS writer. |
| MusicXML import/export | Partial | Supported partwise subset and MXL input; extensive notation/layout fidelity still depends on missing model features. |
| MuseScore input | Partial | MSCX/MSCZ v2–4 subset. This is useful additional scope, not a substitute for Finale parity. |
| MIDI interchange | Partial | Type-1 output plus exact or explicitly grid-quantized MIDI import. Adaptive transcription, captured controllers and performance editing remain open. |
| Batch conversion and file migration | Partial | Single-file CLI commands and demos; needs folders, reproducible reports and mixed-score error handling. |
| Native Linux | Complete | Built/tested on development Linux; portable package verified. |
| Native macOS | Partial | Verified on Apple silicon, macOS 27: tests, packaged app, sampled audio, native file dialogs and core shortcuts. CI also builds and packages on macOS (`pm:rust:macos`). Intel Macs, older supported macOS versions and cross-platform output comparison remain open. |
| Native Windows | Unverified | Build/package/CI recipes exist; platform host, audio, dialogs, shortcuts and packaging tests still required. |
| Installation and OS integration | Partial | Portable Linux/Windows packages and an ad-hoc signed macOS app with its own icon; no Developer ID signing, notarization, installers or tested document associations. |
| Keyboard and screen-reader accessibility | Partial | Expanded entry profiles exist. Canvas notation lacks a validated semantic accessibility tree and full keyboard editing. |
| Light/dark appearance | Complete | Remembered switch; monochromatic dark chrome and preview highlights are the default. Paper/export appearance remains suitable for printing. |
| Localization, alternate layouts and high DPI | Unverified | No locale catalog or comprehensive native tests. English, US shortcut assumptions require review. |
| Recovery and long-score behavior | Partial | Atomic explicit save, undo and input bounds. Needs crash recovery, autosave and documented performance at practical orchestral scale. |

File-format reference:
[Finale file types](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/def-finale-file-extensions.htm),
[MusicXML import](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/sub-import.htm),
and [MIDI interchange](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/MIDI_files.htm).
The precise present format limits are in [COMPATIBILITY.md](COMPATIBILITY.md).

## Acceptance gates and implementation order

1. **Command compatibility and rhythm foundation.** Explicit entry profiles;
   context-aware dispatch and focus rules; complete durations; exact tuplets;
   conventional notation, MIDI and sampled-audio timing tests.
2. **Polyphony and score structure.** Layers/voices, instrument/staff separation,
   stable object anchors, regional meter/key/clefs/tempo and safe editing.
3. **Expressive notation.** Per-note ties, articulations, text, slurs, hairpins,
   ornaments, grace notes and region-spanning graphics across page breaks.
4. **Vocal and fretted notation.** Multi-verse lyrics, chord suffixes/diagrams,
   tablature and all required entry/edit/spacing workflows.
5. **Form and instrumental writing.** Repeats/endings/coda, transpositions,
   percussion, cross-staff writing, cues, ossia and staff styles.
6. **Production engraving.** Editable layout, collision handling, fonts,
   graphics, linked/voiced parts, multimeasure rests and batch printing.
7. **Performance and recording.** MIDI input/import/output, tempo/controller
   maps, expressive playback, repeat traversal, recording and audio tracks.
8. **Library and extension compatibility.** Native VST2/AU hosting and ARIA
   integration using installed licensed assets; notation library migration;
   independent arranging/scripting functionality.
9. **Format fidelity.** A diverse, redistributable Finale/MuseScore/MusicXML
   corpus covering every completed feature; per-feature loss reports; no
   silent pitch/rhythm changes; native save/reopen and export reimport checks.
10. **Release qualification.** Native Windows/macOS/Linux builds; shortcut
    tests for each OS/profile; accessible editing; long orchestral scores;
    packaging, recovery and visual/aural reference comparisons.

A row is complete only after an editor operation can create and modify it,
undo/redo and native reopen preserve it, printed output is inspected,
interchange preserves it where the target format allows, and audible timing
is checked when relevant. Unsupported imported material must fail clearly or
produce a visible loss report. Full parity additionally requires reviewing the
[Finale topic index](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Encyclopedia.htm)
for commands within each completed workflow; this grouped audit is not an
enumeration of every submenu, plug-in parameter or glyph.

## Current implementation record

This section records changes made after the audited baseline. The owner of an
implementation must record its tests and remaining limitations before updating
the corresponding status above. **No full-parity milestone has been reached.**

- **Entry command maps:** added separate Simple Entry Laptop and Speedy maps,
  remembered profile selection, platform-specific redo/history bindings,
  compatible duration order, chord/interval entry, diatonic pitch movement,
  rests, ties, accidentals and navigation. Seven focused map tests pass,
  including platform Delete aliases and rejecting unsupported modified entry
  commands. The working application handlers pass the full Linux test suite; native macOS and Windows shortcut validation remains open. [SHORTCUTS.md](SHORTCUTS.md) lists the supported subset;
  standard/keypad entry, custom shortcuts, marking triggers, complete Speedy
  commands and native macOS keyboard validation remain open.
- **Rhythms and layers:** breve through 128th, optional `actual:normal` ratio
  counts from 1 through 32, and four independent rhythms per staff. Native
  saves keep backward-compatible layer 0 defaults. MusicXML/MuseScore preserve
  up to eight source voices on their staff; direct MUSX reads its four layer
  frames. Engraving separates stems/beams/rests by layer; MIDI and sampled
  playback separate layers to avoid tie or repeated-pitch interference.
  Sixteen rhythm/layer regressions accompany this work. This is partial tuplet
  support: the 480-PPQ score grid rejects fractional ticks rather than rounding
  them. Ordinary triplets and representable 5:4 ratios work, while a 7:4 eighth
  does not. Nested, mixed-value and cross-bar grouping remain open. Four-frame MUSX coverage uses synthetic fixtures;
  the real Finale 27.4.1 fixture remains a basic single-layer score. Meter
  denominators now range from 1 through 128 in powers of two, with 1–32 beats.
- **Entry editing:** triplet conversion creates two placeholder rests that
  subsequent notes replace; prepared Speedy triplets stop after three entries.
  Duration/dot changes keep an advancing cursor at the new end and extend the
  last measure only when appropriate, respecting the measure limit. Individual
  chord-tone edits and backward ties preserve the editing location. Focused
  entry tests cover these behaviors, layers and bounded continuation.
- **MIDI import:** Standard MIDI File types 0 and 1 with PPQ timing, channels,
  ports, programs, initial tempo/meter/key and initial volume/pan. Exact note
  timing is rescaled to 480 PPQ; ordinary and exact conventional tuplet notation is inferred,
  including bar-crossing ties. Overlapping voices or unequal chord velocities
  become separate editable staves. Importer regressions cover supported and
  malformed input, including Encore's orchestral MIDI round trip. In exact mode, fractional-grid/unsupported rhythms,
  SMPTE timing, type 2 and channel-10 drums are rejected. MIDI import also exposes an explicit quantization grid, with adjusted-note count and maximum endpoint shift reported; the exact default never silently rounds timing. Controllers, pedal,
  bends, aftertouch, SysEx and later tempo/meter/key/mixer changes are not
  retained; visible warnings identify losses. See the
  [MIDI Association's SMF overview](https://midi.org/standard-midi-files).
- **Ordinary articulations:** accent, marcato, tenuto and staccatissimo have
  native fields, Inspector controls, original vector symbols, MusicXML output,
  MusicXML/MuseScore import and MIDI/procedural/SF2 performance. Twelve focused
  tests cover native compatibility/validation, glyphs, both readers and audible
  or scheduled playback effects. Legacy scores with no added markings retain
  their prior gate and velocity calculations. New marks use deterministic
  bounded performance rules: accent adds 12 velocity units, marcato adds 18
  with a 72% gate, tenuto adds 3 with a full gate, and staccatissimo uses a 30%
  gate. Combined marks use the strongest accent and shortest gate; zero
  velocity stays silent. These are ordinary performance defaults, not Human
  Playback or library keyswitch emulation. A tied continuation governs final
  release; imported split marcato values warn about that precedence. Fermata
  pauses and custom articulation definitions remain pending.

- **Engraving and integration qualification:** shared nonlinear time maps keep displayed staves aligned and provide an inverse for mouse entry. Short-note bursts receive more space; very dense full bars and manual production layout remain open. Staff dynamics are deduplicated across layers and reserve room beneath notes and articulations. The original sampled Carol rendering remains byte-identical after the new empty-default metadata and layer routing.

- **Vocal underlay and phrase curves:** lyrics use persistent `(staff, measure,
  onset, layer)` anchors with 1–512 numbered lines per Verse/Chorus/Section.
  Atomic text assignment recognizes syllable hyphens and underscore melismas,
  rejects exhausted melodies without partial edits, and leaves other lyric
  lines unchanged. MusicXML retains line kinds, syllabic values, undertie
  elisions, baseline offsets and explicit extension endpoints. MuseScore 2–4
  readers retain supported lyric verses and legacy/modern same-layer slurs.
  Phrase curves store direction, arch height and endpoint offsets; printed
  vector fragments continue across systems and pages. Shared spacing reserves
  room for ordinary lyric syllables and lower-staff baselines. Tests cover
  native persistence, atomic invalid edits, XML round trips, MuseScore forms,
  unsupported-feature warnings and continuation geometry. Rich lyric font
  styling, above-staff lyrics, arbitrary slur Bézier control points,
  cross-staff/cross-voice curves and full Finale lyric-editor behavior remain
  explicitly partial. See the W3C MusicXML references for
  [lyrics](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/lyric/),
  [word extensions](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/extend/)
  and [slurs](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/slur/).


### Encore 0.7 integration qualification

The Cantabile study combines multiple numbered lyric lines, a cross-system
melisma, phrase slurs, first/second endings, piano grand-staff parts, B-flat
clarinet and F-horn written transpositions. Native reopen and MusicXML round
trips are exercised separately from PDF/SVG engraving and performed audio/MIDI.
Lyrics and slurs have contextual entry/edit controls; repeat/navigation edits
preflight the full route; linked views map all hit tests and written entry back
to shared concert pitches. Platform-specific lyric/slur/part shortcuts are
listed in [SHORTCUTS.md](SHORTCUTS.md). Single-event clipboard preserves lyric
syllables, with region-spanning underlay/curves still pending. Regression checks
cover focus, undo/redo, exhausted lyric input, dangling note/staff anchors,
written part entry, hidden staff selection and protected navigation targets.
The default remains monochromatic dark, with the persisted light option.

These are implemented workflows with explicitly partial Finale coverage. The
advanced limitations in their table rows remain open; full Finale parity has
not been achieved.


Local Linux release verification: 202 library and 83 editor/CLI tests pass;
format and all-target Clippy checks pass, with warnings denied. Cantabile's
MusicXML round trip retains all 65 syllables, both phrase curves, alternate
endings and all note pitches. Its sampled render is 27.5 seconds plus a
three-second release, with no clipped PCM samples. Full-score and three part
PDFs were inspected; the piano uses an A4 MediaBox. Both UI themes were rendered
with actual egui meshes. Carol's sampled regression SHA-256 remains
`fda033e7c61f0f5a0c15cc66e1e9046d852595c45123eb9f5b841262f1e8a82f`.
Native macOS/Windows qualification and the remaining partial rows stay open.

### Encore 0.8 integration qualification

- **Production layout foundation:** full scores and each linked part now save
  validated paper formats, margins, staff scale and spacing, explicit system
  and page breaks, locked system membership, relative measure width weights,
  publication headers/footers, copyright and starting page number. Staff scale
  changes printed symbols and editor hit maps without stretching the physical
  PDF sheet; page text remains legible at its independent text size. The layout
  dialog edits the current score/part format, with lock/unlock commands over
  selected visible systems. Structural measure edits remap formatting indices.
  Tests cover legacy format defaults, conflicts and bounds, native persistence,
  page/system membership, aligned weighted widths, scaling/hit-map inversion,
  publication text and independent written-part metadata. Custom paper,
  mirrored margins, beat-chart editing, drag layout tools, mixed staff sizes,
  title-page composition and comprehensive dense-score collision handling
  remain open. This is a production layout foundation, not full Page Layout
  tool parity.

- **Regional editing:** source-aware whole-measure selection supports atomic
  event/region cut, copy, replacement, empty-only and inserted-stack paste.
  Native annotations, pitch-specific entry styles and complete contained spans
  travel with the music; losses at copy boundaries are reported. Stack edits
  remap both score and linked-part formatting. Chromatic, spelled and key-aware
  diatonic regional transposition are available. Partial measures, filtered and
  repeated paste, arbitrary rhythmic insertion and clip files remain open.
- **Manual engraving and ties:** anchored appearance overrides support stem
  direction, break/join/flat beams, visibility, cue head scale, six notehead
  shapes and per-pitch accidental/tie choices. Native saves, linked written
  projections and clipboard preserve these fields. MusicXML exports standard
  visible elements plus valid hidden metadata for exact Encore round trips.
  Validation and engraving index overrides by source onset; large documents
  avoid a full override scan for every rendered note. General custom glyphs,
  rest offsets, arbitrary stem lengths, beam angles and cross-staff groups
  remain open.
- **Contextual shortcuts:** added Simple/Speedy engraving commands, global
  platform layer selection, Speedy layer navigation and selection/layout range
  commands. Windows Fit Measures uses Ctrl+M; macOS uses Command+Shift+M.
  Text and modal focus remain protected. Native physical keypad/Clear/asterisk
  validation, standard profile, programmable metatools and all unsupported
  workflows remain open.

Local Linux 0.8 qualification: **243 library and 100 editor/CLI tests** pass;
format, all-target Clippy with warnings denied and optimized release build pass.
The two new native studies have inspected PDF previews. Production Layout's
MusicXML round trip preserves 65 lyric records, two slurs, two expressions, a
hairpin, a tempo ramp and its repeat; Entry Engraving preserves all 13 entry
styles, including its partial chord tie. Both modal windows were rendered at
980×680 with actual egui meshes and fonts. The production sampled render lasts
24.887 seconds plus a three-second release and contains no clipped PCM samples.
Carol's 83-second sampled WAV remains byte-identical to the 0.7 regression hash.
The monochromatic dark default, light option and native-platform limitations
remain unchanged.

### Encore 0.9 integration qualification

Grace groups, letter-name harmony/fretboards and octave/pedal/trill/glissando
lines now have native models, editors, vector engraving and documented
MusicXML/MuseScore interchange. Shared performed notes/controllers drive both
audio engines and MIDI, including borrowed grace timing, fixed-interval
ornaments, restricted sostenuto, sustained CC11 envelopes, optional harmony
and selected GM technique changes. Independent accompaniment-controller and
sample-bank limitations remain explicit in COMPATIBILITY.md.

Source-linked chord and grace hits, ottava/written-pitch entry, note-attached
versus free-beat lifecycle repairs, event clipboard v4, whole-region metadata
and part-switching have controller regressions. Go to Measure, page scrolling,
page fit, rendered-audio seeking, cursor-start and performed-range loops extend
listening/navigation without modifying printed source rhythms. Tempo clocks are
cached across selection changes. Native physical keyboard/audio/platform
qualification remains separate from display-independent controller checks.

Local Linux qualification: **287 library and 118 editor/CLI tests** pass; format,
all-target Clippy with warnings denied and optimized release build pass.
Both new native studies export PDF/SVG/MusicXML/MIDI and sampled WAV. Their
printed pages and dark editor were inspected. Ornaments retains all eight
grace groups and supported chord/frame geometry; Performance Lines retains all
four lines, ten expressions, hairpin and tempo ramp through MusicXML. Standard
MusicXML frames do not retain tuning, and imported field order can differ.
Both sampled study renders contain no clipped PCM samples. Carol remains
byte-identical to the recorded 0.7/0.8 sampled SHA-256. The default remains
monochromatic dark with a remembered light option. Full Finale parity has not
been achieved; remaining table gaps and native-host checks remain open.


### Encore 0.10 integration qualification

Each of four layers now carries two independent rhythmic voices. Native primary
defaults remain omitted for old-score compatibility. Secondary branches retain
validated launch points; Speedy apostrophe and toolbar V1/V2 operate within the
current layer. Navigation, ties, lyrics, slurs, grace and entry styles retain
voice identity. Launch deletion is refused atomically while a dependent branch
remains; a primary rest can continue launching it. All note entry also validates
glissando endpoints, pedal capture and annotation invariants before accepting
the edit. Keyboard/undo/redo frames exercise the new workflow.

Vector engraving separates simultaneous heads and hit maps, opposes paired
stems, and keeps secondary branch beams and tuplet groups separate. It does not
invent leading/trailing secondary rests. MusicXML IDs 1–8 and source labels
preserve eight lanes; implicit secondary gaps use `forward`, explicit rests
remain notes and valid hidden metadata retains launch points. Documented direct
MUSX controller/v2 branches now use their own cursor without advancing Voice 1;
orphan/nested/overlapping branches are rejected. Real direct-MUSX Voice 2 fixture
qualification and unsupported tuplets/grace/cross-staff structures remain open.

MIDI, sample playback and procedural playback keep equal-pitch lifetimes
independent. Dynamics, hairpins, technique changes and octave-display lines
remain layer-scoped; pedal covers all notation voices. Chord accompaniment uses
separate lanes 8–15. Event clipboard v5 and regional clipboard v2 prevent older
clipboard readers flattening secondary content; source-linked projections and
whole regions retain launch/style identity. Isolated event paste reports when
it detaches a secondary launch.

Local Linux qualification: **311 library and 126 editor/CLI tests** pass; format,
all-target Clippy with warnings denied and the optimized release build pass.
Independent Voices and Eight Voice Engraving export/reopen supported rhythms,
pitches, voices and launch points through MusicXML, and render PDF/SVG/MIDI and
sampled WAV. Both printed studies and both actual egui themes were inspected.
Neither sampled study clips; Carol's sampled regression remains byte-identical.
Dense multi-voice collision optimization, platform keyboard qualification and
all remaining partial/missing audit rows stay open.

### Advanced slur checkpoint (0.11)

Same-staff cross-voice/layer phrases, solid/dashed/dotted styles and asymmetric
manual controls are implemented end to end. Number levels follow MusicXML
document order, including stops serialized before starts in independent voices;
grace connectors use the same allocation. Native geometry and source endpoint
identity survive linked projections and bounded Encore MusicXML metadata.
Cross-staff curves remain explicit gaps because native staves currently export
as separate MusicXML parts. Beat-attached shapes, wavy strokes, per-system
control overrides and Finale's complete automatic collision/profile engine are
not claimed. The implementation follows the public [MusicXML slur reference](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/slur/)
and [number-level rules](https://www.w3.org/2021/06/musicxml40/musicxml-reference/data-types/number-level/),
with [Finale's documented slur editing](https://usermanuals.finalemusic.com/FinaleWin/Content/Finale/Slurs.htm)
as the clean-room workflow reference.


### Encore 0.11 integration qualification

Voiced linked parts retain explicit source event/tone maps after filtering and
written transposition. The manager supports per-staff layer/voice masks and
chord ranks, including conditional behavior in multi-layer measures. Filtered
annotation losses are reported. Read-only part views provide Edit source score
and standalone extraction; entry, cut/copy/paste and regional editing cannot
silently alter hidden music. Layout, mixer controls and history remain usable.
CLI extraction selects a stable part ID or one-based number, using written
pitches for PDF/SVG and concert pitches for native/XML/MIDI/audio.

Turns, inverted turns, lower/upper mordents, upward/downward rolls and
non-arpeggiate signs have native models, editors, original vector symbols,
MusicXML/MuseScore interchange and shared performed scheduling. Key-derived
neighbors and explicit semitone overrides, bounded window/delay, grace/repeat
interactions and tied continuations are covered. Principal sustain remains
continuous after the ornament. Implicit global fermata time, measured tremolos,
cross-staff rolls and complete Human Playback interpretation remain open.
Performed same-key sostenuto reattacks fail visibly.

The advanced slur checkpoint above adds same-staff cross-voice/layer geometry,
styles and numeric control points. Small-window controls scroll within the
viewport, with a real-frame reset/style regression. Cached ornament indices
reserve head/accidental, grace and roll columns and vertical clearance. Event
clipboard v6 and region v3 preserve ornaments and advanced slur metadata while
continuing to accept older supported versions. Whole-number decimal MusicXML
alterations now parse consistently; fractional/microtonal pitches still fail
explicitly.

Local Linux qualification: **354 library and 133 editor/CLI tests** pass; format,
all-target Clippy with warnings denied and the optimized release build pass.
Three new native studies export/reopen supported slur/ornament semantics, and
three voiced parts extract/reopen with retained concert pitches. PDF/SVG, MIDI
and sampled WAV exports and bounded editor dialogs were inspected. Sampled
studies do not clip; Carol's sampled regression remains byte-identical. Full
Finale parity and native macOS/Windows qualification remain open.

### Encore 0.12 integration qualification

Unpitched percussion now has a separate sound identity boundary. One/five-line
staffs retain independent sound IDs, names, positions, vector heads and optional
playback keys. Named entry, mapped mouse placement, chord-head selection,
percussion grace groups, ties, eight voices, linked parts and clipboard domains
preserve these identities. Keys, accidental/respelling tools and melodic
transposition cannot reinterpret drum tokens. Map edits validate atomically;
used missing IDs and stale editor snapshots cannot overwrite the score.

The active SF2 exposes exact bank-128 kit programs. All voices on a staff share
one kit channel, supporting cross-voice exclusive-class choking, simultaneous
same-key coalescing and stale note-off suppression after retriggers. Audio/MIDI
report unmapped sounds or unavailable kits. Procedural mode reports its sampled
percussion requirement. Arbitrary kits can contain empty key zones, so assigning
a numeric key does not guarantee a sample exists. The bundled bank's thirteen
kits are probed with known populated keys. Sustained per-layer controllers,
external input maps and full percussion performance rules remain open.

MusicXML writes standard unpitched/display/instrument/one-based MIDI keys and
retains exact native maps; MuseScore definitions and SMF channel10 import into
the supported representation. Exact per-sound grace, map/tone identity and
one-line geometry round trips are covered. SMF uses two reserved ports per staff
and a merged drum channel; all 64 staves/16 pitched lanes fit through port 127.
MusicXML numeric ports above 16 are omitted. Event clipboard v7 and region v4
preserve compatible sound contexts while older supported versions remain pitched.
Silent harmony labels still transpose as pitched annotations over drum staves.

Local Linux qualification: **380 library and 145 editor/CLI tests** pass
(the complete 523-test sweep plus minimum-window and written-harmony regressions),
all-target Clippy with warnings denied, format checks and optimized build pass.
The new native Percussion Maps Study exports PDF/SVG/XML/MIDI/sampled WAV and
three independently extracted parts. Native/XML maps and principal/grace tokens
are exact; MIDI reports inferred voice splitting. Two-page full-score and
one-line part PDFs and the 980×680 map dialog were inspected. The study and parts
do not clip; Carol remains byte-identical to 0.11. First Light's two SVG pages are
also byte-identical. See [PERCUSSION.md](PERCUSSION.md) for the remaining gaps.

### Encore 0.13 integration qualification

Visual staff groups are saved independently in full-score and linked-part page
formats. Nested/overlapping bracket, brace, line and square symbols have full and
abbreviated labels, endpoint adjustments and separate/through/between barline
policies. Most-specific spans take precedence, with later definitions breaking
ties. Legacy automatic presentation and an explicitly empty group list remain
distinct. Source-aware projection/extraction splits misleading reordered spans
with warnings; structural staff removal repairs definitions. MusicXML numbered
part groups, initial multi-staff part symbols and basic MuseScore brackets
interchange without merging instrument or voice identities.

Measured single-note/chord tremolos and alternating equal quarter/half pairs
retain source durations while paired printed values double. Cached vector
geometry supports strokes, paired connectors, common automatic stems and
slur/grace/underlay clearance. The shared performed timeline handles borrowed
grace timing, articulation, dynamics, repeats, bounded pulses and percussion
mapping. Same-key slur gates cannot cut later attacks; drum hairpins progress
across roll pulses and reset on repeat visits. Native and standard MusicXML
representations retain the supported semantics, including the paired 2:1 ratio;
basic MuseScore single-chord tremolos import. Event clipboard v8 retains single
marks; region v5 retains complete pairs and structural anchor changes. Copying a
single pair endpoint reports the omitted span.

Local Linux qualification: **425 library and 157 editor/CLI tests** pass, along
with all-target Clippy with warnings denied, formatting and the optimized build.
Real-frame tests exercise draft saving, source rhythm preservation, independent
part formatting, minimum-window controls and undo. The new study exports
PDF/SVG/XML/MIDI/sampled WAV; its twelve tremolos, source rhythms and group maps
roundtrip exactly, including independently extracted piano and kit parts. Both
full-score pages, both part PDFs and dark/light editor dialogs were inspected.
Sampled renders do not clip. Carol audio and both First Light SVG pages remain
byte-identical to the previous checkpoint.

This closes the current group/tremolo foundation. Fermata clock holds,
unmeasured/buzz and complex paired tremolos, measure-repeat presentation,
empty-staff hiding, multimeasure rests, semantic multi-staff XML export and full
Finale shortcut/production parity remain open. Very large tremolo-heavy scores
also need broader profiling of annotation display-index reuse. See
[STAFF_GROUPS.md](STAFF_GROUPS.md) and [TREMOLOS.md](TREMOLOS.md).

### macOS qualification (Apple silicon)

Encore was first qualified on a native Mac: Apple silicon (arm64), macOS 27.0.1,
Rust 1.99.1. Formatting, all-target Clippy with warnings denied and all **425
library and 157 editor/CLI tests** pass. Editor integration tests now press the
macOS bindings (Command, Command+Shift+Z redo, Command+Option layer selection)
instead of the Windows/Linux keys.

The optimized build packages into an `.app` that now runs as **Encore** (the
application menu previously read "encore"), carries an icon generated from the
Encore logo, and is sealed with an ad-hoc signature that passes
`codesign --verify --strict`. From the unpacked bundle, launched outside the
repository, the CLI finds the bundled SoundFont under `Contents/Resources`,
exports both demos in every format and renders sampled WAV; `--audio-check`
plays through Core Audio.

In the running app, the editor renders correctly on a Retina display.
Command+N, A–G entry, duration keys, Command+Z, Command+Shift+Z, Command+Y
(undo/redo list), Command+Option+2 (Layer 2) and Space playback behave as
[SHORTCUTS.md](SHORTCUTS.md) documents, and Command+O opens the native macOS
Open panel. Menus show macOS key labels.

Open: an Intel or universal build, older supported macOS versions, Developer ID
signing and notarization, Finder document-open events and
a byte comparison of exports against a Linux build. The committed `examples/`
outputs date from 0.5 and no longer match current output on any platform, so
they cannot serve as that reference. The editor exposes no accessibility tree to
VoiceOver (eframe's AccessKit support is not enabled).

### Regional key signatures

Key changes are stored as `notation.keys` (measure, fifths) after the opening
`key_fifths`; files without changes are unchanged. `keys::key_at` drives
engraving, accidental state, entry spelling, mouse entry, diatonic
transposition and ornament neighbors. A change inside a system draws naturals
for outgoing accidentals the new key drops, then the new signature, and widens
the measure lead-in; a system starting in a new key shows only that key.
Inserting or deleting measures keeps every surviving bar in its key. Written
parts transpose each change. MusicXML export writes `<key>` attributes at each
change; MIDI export emits key signature events along the performed order, so a
repeat into an earlier key restates it. MusicXML, MuseScore and MIDI imports
retain changes instead of reporting them as losses.

Local qualification on macOS: formatting, all-target Clippy and **437 library
and 158 editor/CLI tests** pass, including a real-frame test of the Key change
dialog with undo. First Light with three changes was exported and its pages
inspected. Courtesy signatures at system ends, independent per-staff keys and
mid-measure changes remain open.

### Clef changes

Clef changes are stored per staff as `notation.clefs` (part, measure, clef);
`Part::clef` stays the opening clef, so existing files are unchanged.
`clefs::clef_at` drives the display pitch index, so noteheads, ledger lines,
stems, tuplets, key signature positions and mouse entry all follow the bar's
clef. A change is drawn at three-quarter size, right-aligned before the
preceding barline, with room reserved in that bar; at a system end it serves
as the courtesy clef, and the next system opens in the new clef. Inserting or
deleting measures keeps every surviving bar in its clef, removing a staff drops
its changes, and linked parts carry changes for their staves. MusicXML export
writes `<clef>` attributes beside any key change at that bar; MusicXML and
MuseScore imports keep clef changes instead of reporting them as losses, moving
a change inside a bar to the next barline with a warning.

Local qualification on macOS: formatting, all-target Clippy and **445 library
and 159 editor/CLI tests** pass, including a real-frame Clef change dialog test
with undo and an engraving test confirming middle C moves twelve staff steps
across a treble-to-bass change. First Light with clef changes on two staves was
exported and inspected. Mid-measure changes and octave/other clefs remain open.

### Time signature changes

Meter changes are stored as `notation.meters` (measure, numerator,
denominator) after the opening `time_numerator`/`time_denominator`, so files
without changes are unchanged. The fixed `measure_ticks()` was removed;
`Score::measure_ticks_at`, `measure_start`, `locate` and `meters::Timing`
(bar starts computed once) now drive validation, entry and cursor movement,
the tempo map, expression envelopes, octave lines, chord playback, repeat
unrolling, procedural and sampled audio, MIDI and MusicXML export, linked
part projection, region clipboards (which carry per-bar meters and paste only
onto matching meters) and every importer. A change is drawn after its barline,
after any key change, sized by its digit count and clear of the first note's
accidentals; a system that starts with a change shows it in the header. MIDI
export emits time signature events along the performed order. MusicXML and
MuseScore imports retain changes that every staff shares; MIDI import places
a change at the barline it falls on, or the next one with a warning.

Local qualification on macOS: formatting, all-target Clippy and **451 library
and 160 editor/CLI tests** pass, including a real-frame dialog test that a
change stranding notes is refused, round trips through MusicXML and MIDI, and
playback length across 6/4 and 12/8 bars. Both demos' 36 exported files
(PDF, SVG, MusicXML, MIDI, WAV and project) are byte-identical to the previous
commit, confirming scores without changes are unaffected. First Light with
6/4, 12/8 and 4/4 changes was exported, played (22.2 s, exactly 40 beats at
108 BPM) and inspected. Courtesy time signatures and compound-meter rest
grouping remain open; the Finale reader still requires one meter.

### Courtesy signatures

When the next system opens with a key or time signature change, the current
system reserves space after its final barline and draws the courtesy key
(with cancelling naturals) and time signature there, so the change is
announced before the turn. Clef changes were already drawn before the
barline, which doubles as their courtesy. An engraving test confirms the
final barline moves left only when the following system changes.

### Pickup measures

A pickup is stored as `notation.pickup`, the first measure's length in ticks;
files without one are unchanged. `Score::measure_ticks_at(0)` returns it, and
`measure_start`/`locate` shift every later bar, so playback, MIDI, MusicXML,
repeats, tempo and every per-bar consumer follow without special cases. Score
properties → Pickup sets it in beats of the opening meter. Turning a pickup on
moves music written against the next barline (how earlier imports stored
pickups) to the start of the short bar together with its notation; music that
already starts the bar stays, and turning the pickup off right-aligns it
again. Changes that would cut off music, a pickup as long as a full bar, and
an opening meter change that would make the pickup complete are refused.
Inserting or deleting measures at the start ends the pickup.

Engraving numbers the bar after the pickup as 1 and leaves the pickup
unnumbered, draws the pickup narrower in proportion to its length, fills an
empty pickup with rests of its length rather than a bar rest, and groups its
beams from the following barline. MusicXML export writes the pickup as
`<measure number="0" implicit="yes">`; MusicXML (implicit first measures) and
MuseScore (shortened first measures) imports now produce a real pickup instead
of right-aligning it inside a full bar.

Local qualification on macOS: formatting, all-target Clippy and **458 library
and 160 editor/CLI tests** pass; both demos' 36 exported files remain
byte-identical. First Light rewritten with a one-beat pickup plays 16.1 s (one
beat plus seven bars at 108 BPM) and its pages were inspected. MIDI import
cannot detect pickups, and existing Encore files with right-aligned pickups
are converted only when the user turns the pickup on.

### More clefs and clef changes within a bar

`Clef` now covers tenor, soprano, mezzo-soprano, baritone, treble 8vb, treble
8va and bass 8vb alongside treble, bass and alto. Each clef is described by
its symbol (G, F or C), the line it sits on and an octave offset, from which
staff positions, key-signature placement, the drawn symbol (moved to its line,
with a small 8 for octave clefs) and the MusicXML sign/line/octave-change are
derived. Tenor-clef sharps use the conventional low pattern.

Clef changes carry a tick, so a change can start mid-bar. The display index
looks up the clef at each note's position; spacing reserves room before the
note, where the change is drawn small and clear of its accidentals. Measure
insertion and deletion keep mid-bar changes inside their bars. MusicXML export
writes them with backup/attributes/forward at their position, and MusicXML
and MuseScore imports keep them instead of moving them to the next barline.
The Clef change dialog takes a beat as well as a measure.

Key signatures remain measure-based, matching Finale, whose key changes are
attached to measures; a mid-measure key change is not modeled.

Local qualification on macOS: formatting, all-target Clippy and **460 library
and 160 editor/CLI tests** pass, including every clef's named pitch and
MusicXML mapping, a mid-bar change moving middle C twelve steps and the
following note right, and round trips of mid-bar, tenor and bass 8vb clefs.
Both demos' 36 exported files remain byte-identical; First Light with octave,
tenor and baritone clefs and a mid-bar change was exported and inspected.

### Opening accidentals and compound-meter rests

A measure's lead-in after its barline was a fixed width, so an accidental on
its first note could touch the barline. The lead-in now widens when any
displayed staff's downbeat note shows an accidental (one column or two), sized
so the accidental clears the barline without reflowing systems: Carol of the
Bells keeps its page count, and only its engraved pages change.

In compound meters (6/8, 9/8, 12/8, 6/16 …) gap rests are split at the dotted
beats, with one dotted rest for each complete beat and ordinary rests aligned
from the beat's start for partial beats.

Local qualification on macOS: formatting, all-target Clippy and **462 library
and 160 editor/CLI tests** pass. Both demos' audio, MIDI, MusicXML and project
files and all of First Light remain byte-identical; Carol's PDF and SVG pages
change only for the wider lead-ins.

### Encore 0.14 release

Encore 0.14 gathers the work recorded above since 0.13: native macOS
qualification and app-bundle polish, regional key signatures, clef changes at
barlines and within bars with tenor, soprano, mezzo-soprano, baritone and
octave clefs, time signature changes with per-bar timing throughout, courtesy
key and time signatures, pickup measures, cleared opening accidentals and
compound-meter rest grouping. Scores and exports without these features are
unchanged from 0.13.
