// A plain list of what VoxPlume does and what is still to build.
// Deliberately undesigned: the design is made separately.

// true: works now. "model": built, waits for a local text model. false: not built.
type Status = true | "model" | false;

const STATUS_TEXT = {
  ready: "Included",
  model: "Needs a local text model",
  missing: "Not built yet",
};

const GROUPS: { title: string; features: [string, Status][] }[] = [
  {
    title: "Speak",
    features: [
      ["Dictate into any app", true],
      ["Model catalogue with downloads inside the app", true],
      ["Live dictation, with a live model (Dictate)", true],
      ["Second model with its own shortcut (Dictate)", true],
      ["Switch to the second model while talking (not live models)", true],
      ["Transcribe a file", true],
      ["History keeps what you said", true],
    ],
  },
  {
    title: "Fewer mistakes",
    features: [
      ["Live typing waits until a word is settled", true],
      ["No live typing into terminals or password boxes", true],
      ["Shortcuts restored after the PC sleeps", true],
      ["Say 'new line' or 'new paragraph' (Dictate)", true],
      ["'Tuesday, no, Wednesday' keeps Wednesday (Dictate)", true],
      ["App names spelled properly, such as GitHub (Dictate)", true],
      ["Spoken numbers written as digits, English (Dictate)", true],
      ["Fillers such as 'um' removed", true],
    ],
  },
  {
    title: "Your words",
    features: [
      ["One word list with 'heard as' fixes (My words)", true],
      ["Learn words from a dictation you correct (My words)", true],
      ["Find names of your apps (My words)", true],
      ["Learn by watching your typing", false],
      ["Word packs to download", false],
    ],
  },
  {
    title: "Write",
    features: [
      ["Rewrite selected text with Ctrl+Shift+E (Rewrite)", true],
      ["Tones, shorter, bullet points and humanizer (Rewrite)", true],
      ["Your own rewrite skills (Rewrite)", true],
      ["Word suggestions at your cursor (Ctrl+Shift+Period)", true],
      ["Check a pasted text: English spelling and grammar (Correct)", true],
      ["Spelling dictionaries for 8 languages, downloaded (Correct)", true],
      ["Smart suggestions you accept one by one, English (Correct)", true],
      [
        "LanguageTool pack: instant grammar check, many languages (Correct)",
        true,
      ],
      ["French grammar check (with the LanguageTool pack)", true],
      ["Underlines inside other apps (Correct)", true],
      ["Darija", false],
    ],
  },
  {
    title: "Still to do for typing",
    features: [
      ["Typing as a Windows input method (trial waiting)", false],
      ["Programs run as administrator", false],
    ],
  },
];

const label = (status: Status) =>
  status === true
    ? STATUS_TEXT.ready
    : status === "model"
      ? STATUS_TEXT.model
      : STATUS_TEXT.missing;

// "Say a thing (Dictate)" shows the page name at the right.
const PAGE = /\s*\((Dictate|My words|Rewrite|Correct)\)$/;

export const FeatureList = () => (
  <div className="text-[13px]">
    <div className="mb-3 flex justify-end gap-4 text-xs text-ink-2">
      <span>{`● ${STATUS_TEXT.ready}`}</span>
      <span>{`○ ${STATUS_TEXT.missing}`}</span>
    </div>
    <div className="columns-1 gap-8 min-[833px]:columns-2">
      {GROUPS.map((group) => (
        <section key={group.title} className="mb-5 break-inside-avoid">
          <h2 className="mb-1.5 text-sm font-semibold">{group.title}</h2>
          <ul className="space-y-1">
            {group.features.map(([name, status]) => (
              <li
                key={name}
                className={`flex items-baseline gap-2 ${status === true ? "" : "text-ink-2"}`}
              >
                <i
                  role="img"
                  aria-label={label(status)}
                  className={`size-2 shrink-0 rounded-full border-[1.5px] border-current ${status === true ? "bg-current" : ""}`}
                />
                <span className="flex-1">{name.replace(PAGE, "")}</span>
                <span className="shrink-0 text-ink-2">
                  {status === true ? PAGE.exec(name)?.[1] : label(status)}
                </span>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  </div>
);
