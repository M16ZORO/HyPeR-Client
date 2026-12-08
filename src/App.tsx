// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Activity, Box, ChevronDown, CircleHelp, Compass, Download, Gamepad2, Gauge, Globe2, LayoutDashboard, Newspaper, Play, Plus, Search, Settings, ShieldCheck, SlidersHorizontal, Sparkles, UserRound, Wifi, ScrollText } from "lucide-react";

type Page = "Home" | "Mods" | "Modpacks" | "Servers" | "Profiles" | "Settings" | "Credits";
const nav: { name: Page; icon: typeof LayoutDashboard }[] = [
  { name: "Home", icon: LayoutDashboard }, { name: "Mods", icon: Box },
  { name: "Modpacks", icon: Download }, { name: "Servers", icon: Globe2 },
  { name: "Profiles", icon: UserRound }, { name: "Settings", icon: Settings }, { name: "Credits", icon: ScrollText }
];
const mods = [
  { name: "Sodium", desc: "Rendering engine optimization", tag: "Performance", enabled: true },
  { name: "Lithium", desc: "General game logic optimization", tag: "Performance", enabled: true },
  { name: "FerriteCore", desc: "Reduces memory usage", tag: "Performance", enabled: false },
  { name: "Entity Culling", desc: "Skip rendering hidden entities", tag: "Rendering", enabled: false },
  { name: "ImmediatelyFast", desc: "Optimize immediate mode rendering", tag: "Rendering", enabled: false }
];
export default function App() {
  const [page, setPage] = useState<Page>("Home");
  const [version, setVersion] = useState("1.21.4");
  const [versions, setVersions] = useState<string[]>(["1.21.4", "1.21.3", "1.20.1", "1.19.4", "1.18.2"]);
  const [manifestState, setManifestState] = useState("Loading official Minecraft version list...");
  useEffect(() => {
    invoke<{latest?: {release?: string}; versions?: {id?: string; type?: string}[]}>("fetch_minecraft_manifest")
      .then(data => {
        const ids = (data.versions ?? []).filter(v => v.id && v.type === "release").map(v => v.id as string);
        if (ids.length) { setVersions(ids); setVersion(data.latest?.release ?? ids[0]); setManifestState("Official Mojang version list loaded."); }
        else setManifestState("Mojang returned no release versions.");
      })
      .catch(() => setManifestState("Could not load Mojang version list. Check your internet connection."));
  }, []);
  const [query, setQuery] = useState("");
  const [remoteMods, setRemoteMods] = useState<{project_id:string; title:string; description:string; downloads:number; slug:string}[]>([]);
  const [remoteLoading, setRemoteLoading] = useState(false);
  const [installingMod, setInstallingMod] = useState<string | null>(null);
  const [enabled, setEnabled] = useState<string[]>(mods.filter(m => m.enabled).map(m => m.name));
  const [profile, setProfile] = useState("Default");
  const [notice, setNotice] = useState("HyPeR Client interface online. Game launching is not available in this build yet.");
  const [showProfile, setShowProfile] = useState(false);
  const toggle = (name: string) => setEnabled(v => v.includes(name) ? v.filter(x => x !== name) : [...v, name]);
  return <div className="shell">
    <aside className="sidebar">
      <div className="brand"><div className="brand-mark">H</div><div><b>HyPeR</b><span>CLIENT</span></div></div>
      <div className="nav-label">WORKSPACE</div>
      <nav>{nav.map(({name, icon: Icon}) => <button key={name} className={page === name ? "nav-item active" : "nav-item"} onClick={() => setPage(name)}><Icon size={18}/><span>{name}</span>{name === "Mods" && <i>5</i>}</button>)}</nav>
      <div className="sidebar-bottom"><div className="status"><span className="status-dot"/> LAUNCHER ONLINE</div><div className="side-version">HYPER CLIENT <span>v0.1.0</span></div></div>
    </aside>
    <main className="main">
      <header className="topbar"><div className="crumb">Workspace <span>/</span> <b>{page}</b></div><div className="top-actions"><button className="icon-btn" title="Help"><CircleHelp size={18}/></button><button className="profile-pill" onClick={() => setShowProfile(!showProfile)}><div className="avatar">H</div><span>{profile}</span><ChevronDown size={14}/></button>{showProfile && <div className="profile-menu"><button onClick={() => {setProfile("Default");setShowProfile(false)}}>Default profile</button><button onClick={() => {setProfile("PvP");setShowProfile(false)}}>PvP profile</button><button onClick={() => {setProfile("Survival");setShowProfile(false)}}>Survival profile</button></div>}</div></header>
      <div className="content">
        {page === "Home" && <><div className="welcome"><div><div className="eyebrow"><Sparkles size={14}/> ONE LAUNCHER. EVERY PLAYSTYLE.</div><h1>Ready to <span>play?</span></h1><p>A launcher for every adventure, with a special focus on smooth, competitive PvP.</p></div><div className="build-tag"><span/> EARLY ACCESS BUILD</div></div>
          <div className="hero-grid"><section className="launch-card"><div className="card-glow"/><div className="launch-top"><span className="tiny-label">CURRENT CONFIGURATION</span><span className="loader-chip"><span/> VANILLA</span></div><div className="minecraft-art"><div className="cube cube-one"/><div className="cube cube-two"/><div className="cube cube-three"/><div className="terrain"/></div><div className="launch-info"><div><h2>Minecraft Java</h2><p><span className="green-dot"/> Ready to configure</p></div><div className="version-select"><label>VERSION</label><select value={version} onChange={e => setVersion(e.target.value)}>{versions.slice(0, 100).map(v => <option key={v}>{v}</option>)}</select></div></div><button className="launch-button" onClick={() => setNotice("Minecraft launch is not available yet. The launcher backend and Microsoft sign-in must be completed first.")}><Play size={18} fill="currentColor"/> LAUNCH GAME</button><div className="launch-foot"><ShieldCheck size={14}/> Official account authentication planned <span>•</span> No password stored</div></section>
          <div className="right-stack"><section className="mini-card account-card"><div className="mini-head"><span className="mini-icon"><UserRound size={17}/></span><span>ACCOUNT</span><span className="pending">NOT CONNECTED</span></div><h3>Welcome, player.</h3><p>Connect your Microsoft account to access your Minecraft profile.</p><button className="outline-button" onClick={() => setNotice("Microsoft OAuth is not wired up yet. No credentials are requested or stored by this prototype.")}>Connect Microsoft <Plus size={15}/></button></section><section className="mini-card stats-card"><div className="mini-head"><span className="mini-icon"><Gauge size={17}/></span><span>CLIENT STATUS</span></div><div className="stat-row"><div><small>SELECTED MODS</small><strong>{enabled.length}</strong></div><div><small>GAME VERSION</small><strong>{version}</strong></div></div><div className="progress-line"><span/></div><small className="muted">{manifestState}</small></section></div></div>
          <div className="section-heading"><div><h2>Choose your playstyle</h2><p>One launcher for competitive matches, survival worlds, and everything between.</p></div><button className="text-button" onClick={() => setPage("Profiles")}>Explore profiles <span>→</span></button></div><div className="quick-grid"><button className="quick-card" onClick={() => {setProfile("PvP");setPage("Profiles")}}><div className="quick-icon purple"><Gamepad2/></div><b>PvP setup</b><span>Your competitive profile</span></button><button className="quick-card" onClick={() => {setProfile("Survival");setPage("Profiles")}}><div className="quick-icon blue"><Wifi/></div><b>Survival &amp; SMP</b><span>Your worlds and communities</span></button><button className="quick-card" onClick={() => setPage("Mods")}><div className="quick-icon pink"><SlidersHorizontal/></div><b>Performance mods</b><span>Fine-tune your gameplay</span></button></div>
        </>}
        {page === "Mods" && <><div className="page-title"><div><div className="eyebrow">CUSTOMIZE YOUR GAME</div><h1>Mod <span>Library</span></h1><p>Choose the tools that shape your Minecraft experience.</p></div><button className="primary-small" onClick={async () => { setRemoteLoading(true); try { const result = await invoke<{hits?: {project_id:string; title:string; description:string; downloads:number; slug:string}[]}>("search_modrinth_mods", {query: query || "performance", gameVersion: version, loader: "fabric"}); setRemoteMods(result.hits ?? []); setNotice("Loaded " + (result.hits?.length ?? 0) + " Modrinth results. Select Install to add a compatible Fabric file to your mods folder."); } catch (e) { setNotice("Modrinth search failed: " + String(e)); } finally { setRemoteLoading(false); } }}><Plus size={16}/> {remoteLoading ? "Searching..." : "Browse Modrinth"}</button></div><div className="searchbar"><Search size={17}/><input value={query} onChange={e => setQuery(e.target.value)} placeholder="Filter featured mods..."/></div><div className="mod-list">{mods.filter(m => (m.name+" "+m.desc+" "+m.tag).toLowerCase().includes(query.toLowerCase())).map(m => <div className="mod-row" key={m.name}><div className="mod-symbol"><Box size={19}/></div><div className="mod-copy"><b>{m.name}</b><span>{m.desc}</span></div><span className="tag">{m.tag}</span><button aria-label={"Toggle "+m.name} className={enabled.includes(m.name)?"toggle on":"toggle"} onClick={() => toggle(m.name)}><i/></button></div>)}</div>{remoteMods.length > 0 && <><h2 className="remote-heading">Modrinth results</h2><div className="mod-list">{remoteMods.map(m => <div className="mod-row" key={m.project_id}><div className="mod-symbol"><Globe2 size={19}/></div><div className="mod-copy"><b>{m.title}</b><span>{m.description}</span></div><span className="tag">{m.downloads.toLocaleString()} downloads</span><button className="primary-small" disabled={installingMod === m.project_id} onClick={async () => { setInstallingMod(m.project_id); try { const result = await invoke<string>("install_modrinth_mod", {projectId:m.project_id, gameVersion:version, loader:"fabric"}); setNotice(result); } catch (e) { setNotice("Mod installation failed: " + String(e)); } finally { setInstallingMod(null); } }}>{installingMod === m.project_id ? "Installing..." : "Install"}</button></div>)}</div></>}<p className="notice">Featured mod switches are local selections only; they do not install files. Modrinth Install downloads one compatible Fabric JAR into the default Minecraft mods folder. Required dependencies and profile isolation are not available yet.</p></>}
        {page === "Modpacks" && <PagePlaceholder icon={<Download/>} title="Modpacks" desc="Import, export, and manage complete modded Minecraft setups." action="Import modpack" onAction={() => setNotice("Modpack import will be enabled with the profile and file validation service.")}/>}
        {page === "Servers" && <PagePlaceholder icon={<Compass/>} title="Server browser" desc="Keep your favorite worlds close. Add servers and launch directly into multiplayer." action="Add server" onAction={() => setNotice("Server management is not connected to persistent storage yet.")}/>}
        {page === "Profiles" && <PagePlaceholder icon={<UserRound/>} title="Game profiles" desc="Keep separate versions, mods, memory settings, and worlds organized." action="Create profile" onAction={() => setNotice("Profile creation and isolated game directories are planned.")}/>}
        {page === "Settings" && <SetupPage version={version} onNotice={setNotice}/> }
        {page === "Credits" && <CreditsPage/>}
        <div className="notice-bar"><Activity size={15}/><span>{notice}</span><button onClick={() => setNotice("HyPeR Client interface online. Game launching is not available in this build yet.")}>Dismiss</button></div>
        <footer><span>HyPeR Client <b>•</b> Built for your next adventure.</span><span><span className="green-dot"/> Launcher interface online</span></footer>
      </div>
    </main>
  </div>;
}

function SetupPage({version,onNotice}:{version:string,onNotice:(message:string)=>void}) {
  const [java,setJava] = useState("Not checked");
  const [gameDir,setGameDir] = useState("Loading game directory...");
  const [busy,setBusy] = useState(false);
  const [fabric,setFabric] = useState("Not installed");
  useEffect(() => {
    invoke<{available:boolean;version:string}>("detect_java")
      .then(v => setJava(v.version))
      .catch(e => setJava(String(e)));
    invoke<string>("get_game_directory")
      .then(setGameDir)
      .catch(e => setGameDir(String(e)));
  }, []);
  const install = async () => {
    setBusy(true);
    try {
      const result = await invoke<string>("install_fabric", {gameVersion:version,loaderVersion:null});
      setFabric(result);
      onNotice(result);
    } catch (e) {
      setFabric(String(e));
      onNotice("Fabric setup: " + String(e));
    } finally { setBusy(false); }
  };
  return <div className="placeholder">
    <div className="placeholder-icon"><Settings/></div>
    <div className="eyebrow">WINDOWS GAME SETUP</div>
    <h1>Launcher <span>Setup</span></h1>
    <p>Check Java, locate your Minecraft directory, and install Fabric for the selected release.</p>
    <div className="mod-list">
      <div className="mod-row"><div className="mod-symbol"><Activity size={19}/></div><div className="mod-copy"><b>Java runtime</b><span>{java}</span></div></div>
      <div className="mod-row"><div className="mod-symbol"><Box size={19}/></div><div className="mod-copy"><b>Minecraft directory</b><span>{gameDir}</span></div></div>
      <div className="mod-row"><div className="mod-symbol"><Download size={19}/></div><div className="mod-copy"><b>Fabric Loader</b><span>{fabric}</span></div></div>
    </div>
    <button className="primary-small" disabled={busy} onClick={install}><Download size={16}/>{busy ? "Installing Fabric..." : "Install Fabric for " + version}</button>
    <div className="placeholder-note"><ShieldCheck size={16}/> Uses the official Fabric metadata and installer. A compatible Java runtime is required.</div>
  </div>;
}

function PagePlaceholder({icon,title,desc,action,onAction}:{icon:React.ReactNode,title:string,desc:string,action:string,onAction:()=>void}) {
 return <div className="placeholder"><div className="placeholder-icon">{icon}</div><div className="eyebrow">HYPER WORKSPACE</div><h1>{title}</h1><p>{desc}</p><button className="primary-small" onClick={onAction}><Plus size={16}/>{action}</button><div className="placeholder-note"><Newspaper size={16}/> This section is part of the launcher foundation. Backend integration is next.</div></div>;
}

function CreditsPage() {
  const items = [
    { name: "ChatGPT (OpenAI)", detail: "Primary AI coding assistant used for project-specific code, scripts, configuration, and documentation", url: "https://chatgpt.com/", license: "AI development attribution" },
    { name: "Tauri", detail: "Desktop application framework", url: "https://tauri.app/", license: "MIT / Apache-2.0" },
    { name: "React", detail: "User interface library", url: "https://react.dev/", license: "MIT" },
    { name: "Vite", detail: "Frontend build tooling", url: "https://vite.dev/", license: "MIT" },
    { name: "TypeScript", detail: "Typed JavaScript tooling", url: "https://www.typescriptlang.org/", license: "Apache-2.0" },
    { name: "Lucide", detail: "Interface icon library", url: "https://lucide.dev/", license: "ISC" },
    { name: "Fabric", detail: "Minecraft modding toolchain", url: "https://fabricmc.net/", license: "See upstream project licenses" },
    { name: "Modrinth", detail: "Mod discovery and distribution platform", url: "https://modrinth.com/", license: "Platform and project-specific terms apply" }
  ];
  return <div className="placeholder">
    <div className="placeholder-icon"><ScrollText/></div>
    <div className="eyebrow">OPEN-SOURCE ATTRIBUTION</div>
    <h1>Credits <span>& acknowledgements</span></h1>
    <p>HyPeR Client is built with the help of these projects and communities. Their names and trademarks belong to their respective owners.</p>
    <div className="mod-list">
      {items.map(item => <div className="mod-row" key={item.name}>
        <div className="mod-symbol"><Globe2 size={19}/></div>
        <div className="mod-copy"><b>{item.name}</b><span>{item.detail} · {item.license}</span></div>
        <a className="tag" href={item.url} target="_blank" rel="noreferrer">Website ↗</a>
      </div>)}
    </div>
    <div className="placeholder-note"><ShieldCheck size={16}/> Project code and scripts were developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses. Contact the maintainer on Discord: hyper.cs. Minecraft is a trademark of Mojang Studios. HyPeR Client is independent and unofficial, not affiliated with or endorsed by Mojang or Microsoft. Third-party mods remain subject to their own licenses and terms.</div>
  </div>;
}
