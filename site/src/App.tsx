import { useEffect, useState } from "react";
import { REPO, T as t, WINGET_CMD } from "./i18n";

type Latest = { version: string; setup: string; sha256?: string };

/** Yayınlanmış en son sürüm: publish-download iş akışının yazdığı download/latest.json. */
function useLatest(): Latest {
  const version = "1.0.0";
  const fallback: Latest = {
    version,
    setup: "shock-convert-setup-" + version + ".exe",
  };
  const [latest, setLatest] = useState<Latest>(fallback);
  useEffect(() => {
    fetch("download/latest.json", { cache: "no-cache" })
      .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
      .then((j: Latest) => {
        if (j && /^\d+\.\d+\.\d+$/.test(j.version) && /^[\w.-]+\.exe$/.test(j.setup)) setLatest(j);
      })
      .catch(() => {
        /* yerel geliştirmede ya da ilk yayından önce: son doğrulanan yayın kullanılır */
      });
  }, []);
  return latest;
}

function Logo({size = 36}: {size?: number}) {
  return <img width={size} height={size} src="icon.svg" alt="" />;
}

function Command() {
  const [state, setState] = useState("Copy");
  async function copy() {
    try {
      await navigator.clipboard.writeText(WINGET_CMD);
      setState("Copied");
    } catch {
      setState("Select text to copy");
    }
    setTimeout(() => setState("Copy"), 2200);
  }
  return <div className="cmd"><code>{WINGET_CMD}</code><button onClick={copy}>{state}</button></div>;
}

const formats = ["PNG", "JPG", "WebP", "BMP", "GIF", "TIFF", "ICO"];

function Demo() {
  const [pdf,setPdf] = useState(false);
  const [result,setResult] = useState("");
  return <div className="demo" aria-label="Interactive preview">
    <div className="switch">
      {["Images","Combine PDFs"].map((label,i) =>
        <button key={label} aria-pressed={pdf===!!i}
          onClick={()=>{setPdf(!!i);setResult("")}}>{label}</button>)}
    </div>
    {pdf ? <div className="pdf-demo">
      <div className="row"><Logo size={25}/><strong>Combine PDFs</strong></div>
      <p>2 files · 5 pages</p>
      <div className="doc">Cover.pdf <small>1 page</small></div>
      <div className="doc">Itinerary.pdf <small>4 pages</small></div>
      <button className="primary" onClick={()=>setResult("Combined.pdf · 5 pages")}>Combine PDFs</button>
    </div> : <>
      <div className="photo"><img src="alpine.svg" alt=""/><span>Alpine.png</span></div>
      <div className="menu" aria-hidden="true">
        <div>Open</div><div>Copy</div><div>Rename</div>
        <div className="active"><Logo size={19}/>Shock Convert <b>›</b></div>
        <div>Properties</div>
      </div>
      <div className="submenu">
        {formats.slice(1).map(f=><button key={f} aria-pressed={result==="Alpine."+f.toLowerCase()}
          onClick={()=>setResult("Alpine."+f.toLowerCase())}>{f}</button>)}
      </div>
    </>}
    <div className="hint" role="status">{result ?
      <><span>✓</span> {result} <button onClick={()=>setResult("")}>Reset</button></> :
      pdf ? "Preview only · No files are created" : "Try it — pick a format"}</div>
  </div>;
}

export default function App() {
  const latest=useLatest();
  const dir="download/v"+latest.version+"/";
  const setupUrl=dir+latest.setup;
  const portableUrl=REPO+"/releases/download/v"+latest.version+"/shock-convert.exe";
  return (<>
    <header className="nav">
      <div className="wrap nav-inner">
        <a href="#top" className="brand"><Logo/>Shock Convert</a>
        <nav className="nav-links">
          <a href="#features">Features</a><a href="#download">Install</a><a href="#faq">FAQ</a>
        </nav>
        <a className="gh" href={REPO}>
              <svg viewBox="0 0 16 16" width="20" height="20" aria-hidden="true">
                <path
                  fill="currentColor"
                  d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"
                />
              </svg>
          GitHub ↗
        </a>
      </div>
    </header>
    <main id="top">
      <section className="wrap hero">
        <div className="intro">
          <div className="kicker"><span className="windows"/> For Windows 10 &amp; 11</div>
          <h1>Right-click.<br/><em>Convert.</em></h1>
          <p>Convert images and combine PDFs right in File Explorer. Your originals stay untouched.</p>
          <div className="actions">
            <a className="primary" href={setupUrl}>
              <svg width="20" height="20" fill="none" stroke="currentColor" strokeWidth="1.9" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5"/></svg>
              Download for Windows
            </a>
            <a href="#download">Install with WinGet ↘</a>
          </div>
          <small>v{latest.version} · 64-bit · Free and open source</small>
          {latest.version.startsWith("0.") && <p>PDF merging requires version 1.0 or later.</p>}
        </div>
        <Demo/>
      </section>
      <div className="formats wrap">
        <span>Image formats</span>
        {formats.map(f=><strong key={f}>{f}</strong>)}
      </div>
      <section id="features" className="wrap section">
        <h2>Inside the right-click menu</h2>
        <div className="grid">{t.features.map((item,i)=>
          <article key={item.t}>
            <svg width="32" height="32" stroke="currentColor" fill="none" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" viewBox="0 0 24 24" aria-hidden="true">
              <path d={[
                "M3 6h8m4 0h6M3 12h2m4 0h12M3 18h11m4 0h3M11 4h4v4h-4zM5 10h4v4H5zM14 16h4v4h-4z",
                "M2 8l10-5 10 5-10 5zM2 12l10 5 10-5M2 16l10 5 10-5",
                "M5 10h14v11H5zM8 10V7a4 4 0 0 1 8 0v3M12 14v3",
                "M6 3h8l4 4v14H6zM14 3v5h4M9 12h6M9 16h4"
              ][i]}/>
            </svg>
            <h3>{item.t}</h3><p>{item.d}</p>
          </article>)}</div>
      </section>
        <section id="download" className="section">
          <div className="wrap">
            <h2>{t.download.title}</h2>
            <div className="download">
              <div className="dl-main">
                <div className="dl-card primary">
                  <span className="dl-title">{t.download.winget}</span>
                  <span className="dl-hint">{t.download.wingetHint}</span>
                  <Command />
                </div>
                <a className="dl-card" href={setupUrl}>
                  <span className="dl-title">{t.download.setup}</span>
                  <span className="dl-hint">{t.download.setupHint}</span>
                  <span className="dl-meta">
                    {t.download.version} {latest.version} · x64
                  </span>
                </a>
                <a className="dl-card" href={portableUrl}>
                  <span className="dl-title">{t.download.portable}</span>
                  <span className="dl-hint">{t.download.portableHint}</span>
                </a>
                <div className="dl-links">
                  <a href={`${REPO}/releases`}>{t.download.all}</a>
                  <a href={dir + "SHA256SUMS.txt"}>{t.download.checksum}</a>
                </div>
                {latest.sha256 && (
                  <code className="sha" title="SHA-256">
                    {latest.sha256}
                  </code>
                )}
              </div>
              <div className="dl-side">
                <h3>{t.download.reqTitle}</h3>
                <ul>
                  {t.download.req.map((r) => (
                    <li key={r}>{r}</li>
                  ))}
                </ul>
                <div className="notice">
                  <strong>{t.download.smartTitle}</strong>
                  <p>{t.download.smart}</p>
                </div>
              </div>
            </div>
          </div>
        </section>

        <section id="faq" className="section">
          <div className="wrap narrow">
            <h2>{t.faq.title}</h2>
            {t.faq.items.map((f) => (
              <details key={f.q} className="faq">
                <summary>{f.q}</summary>
                <p>{f.a}</p>
              </details>
            ))}
          </div>
        </section>
      </main>

      <footer className="footer">
        <div className="wrap footer-inner">
          <div className="brand small">
            <Logo size={22} />
            <span>Shock Convert</span>
          </div>
          <nav>
            <a href={`${REPO}/blob/main/LICENSE`}>{t.footer.license}</a>
            <a href={`${REPO}/releases`}>{t.footer.releases}</a>
            <a href={`${REPO}/issues`}>{t.footer.issues}</a>
          </nav>
        </div>
      </footer>
    </>
  );
}
