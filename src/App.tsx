// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
import { useEffect, useState } from "react";
import ServerManager from "./ServerManager";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Activity, Box, ChevronDown, CircleHelp, Download, Gamepad2, Gauge, Globe2, LayoutDashboard, Minus, Newspaper, Plus, Search, Settings, ShieldCheck, SlidersHorizontal, Sparkles, Square, UserRound, Wifi, X, ScrollText } from "lucide-react";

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
  const [profiles, setProfiles] = useState<GameProfile[]>(() => {
    try {
      const saved = window.localStorage.getItem("hyper-client-profiles-v1");
      const parsed = saved ? JSON.parse(saved) as GameProfile[] : null;
      if (Array.isArray(parsed) && parsed.length) {
        const ids = new Set<string>();
        const names = new Set<string>();
        const allowedMemory = new Set([2048, 3072, 4096, 6144, 8192]);
        const normalized = parsed.slice(0, 50).filter((value): value is GameProfile => {
          if (!value || typeof value !== "object") return false;
          const p = value as Partial<GameProfile>;
          if (typeof p.id !== "string" || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,47}$/.test(p.id)) return false;
          if (typeof p.name !== "string" || !p.name.trim() || p.name.trim().length > 40) return false;
          if (typeof p.version !== "string" || !/^[A-Za-z0-9](?:[A-Za-z0-9._-]{0,38}[A-Za-z0-9])?$/.test(p.version) || p.version.includes("..")) return false;
          if (!Array.isArray(p.enabledMods) || typeof p.memoryMb !== "number" || !allowedMemory.has(p.memoryMb)) return false;
          const normalizedName = p.name.trim().toLowerCase();
          if (ids.has(p.id) || names.has(normalizedName)) return false;
          ids.add(p.id);
          names.add(normalizedName);
          p.name = p.name.trim();
          p.enabledMods = p.enabledMods.filter((name): name is string => typeof name === "string" && mods.some(mod => mod.name === name));
          return true;
        });
        if (normalized.length) return normalized;
      }
    } catch { /* Recover with safe defaults if saved data is invalid. */ }
    return [
      { id: "default", name: "Default", version: "1.21.4", enabledMods: mods.filter(m => m.enabled).map(m => m.name), memoryMb: 4096 },
      { id: "pvp", name: "PvP", version: "1.21.4", enabledMods: ["Sodium", "Lithium", "FerriteCore", "Entity Culling", "ImmediatelyFast"], memoryMb: 4096 },
      { id: "survival", name: "Survival", version: "1.21.4", enabledMods: ["Sodium", "Lithium"], memoryMb: 4096 }
    ];
  });
  const [selectedProfileId, setSelectedProfileId] = useState(() => {
    try {
      const saved = window.localStorage.getItem("hyper-client-selected-profile-v1") || "default";
      return /^[A-Za-z0-9][A-Za-z0-9_-]{0,47}$/.test(saved) ? saved : "default";
    } catch { return "default"; }
  });
  const selectedProfile = profiles.find(p => p.id === selectedProfileId) ?? profiles[0];
  const [version, setVersion] = useState(selectedProfile?.version ?? "1.21.4");
  const [versions, setVersions] = useState<string[]>(["1.21.4", "1.21.3", "1.20.1", "1.19.4", "1.18.2"]);
  const [manifestState, setManifestState] = useState("Loading official Minecraft version list...");
  useEffect(() => {
    invoke<{latest?: {release?: string}; versions?: {id?: string; type?: string}[]}>("fetch_minecraft_manifest")
      .then(data => {
        const ids = (data.versions ?? []).filter(v => v.id && v.type === "release").map(v => v.id as string);
        if (ids.length) {
          setVersions(ids);
          setManifestState("Official Mojang version list loaded.");
        }
        else setManifestState("Mojang returned no release versions.");
      })
      .catch(() => setManifestState("Could not load Mojang version list. Check your internet connection."));
  }, []);
  const [query, setQuery] = useState("");
  const [remoteMods, setRemoteMods] = useState<{project_id:string; title:string; description:string; downloads:number; slug:string}[]>([]);
  const [remoteModsVersion, setRemoteModsVersion] = useState<string | null>(null);
  const [remoteLoading, setRemoteLoading] = useState(false);
  useEffect(() => {
    setRemoteMods([]);
    setRemoteModsVersion(null);
  }, [version]);
  const [installingMod, setInstallingMod] = useState<string | null>(null);
  const [verifyingVersion, setVerifyingVersion] = useState(false);
  const [installingBaseClient, setInstallingBaseClient] = useState(false);
  const [resolvingLibraries, setResolvingLibraries] = useState(false);
  const [downloadingLibraries, setDownloadingLibraries] = useState(false);
  const [downloadingAssets, setDownloadingAssets] = useState(false);
  const [extractingNatives, setExtractingNatives] = useState(false);
  const [installingJava, setInstallingJava] = useState(false);
  const [preparingVersion, setPreparingVersion] = useState(false);
  const [buildingLaunchPlan, setBuildingLaunchPlan] = useState(false);
  const [verifiedVersion, setVerifiedVersion] = useState<string | null>(null);
  const [enabled, setEnabled] = useState<string[]>(selectedProfile?.enabledMods ?? mods.filter(m => m.enabled).map(m => m.name));
  const profile = selectedProfile?.name ?? "Default";
  useEffect(() => {
    const active = profiles.find(p => p.id === selectedProfileId);
    if (!active && profiles.length) {
      setSelectedProfileId(profiles[0].id);
      return;
    }
    try {
      window.localStorage.setItem("hyper-client-profiles-v1", JSON.stringify(profiles));
      if (active) window.localStorage.setItem("hyper-client-selected-profile-v1", active.id);
    } catch { setNotice("Could not save profile data in this app session. Check available storage."); }
    if (active) {
      setVersion(active.version);
      setEnabled(active.enabledMods);
    }
  }, [profiles, selectedProfileId]);
  const [notice, setNotice] = useState("HyPeR Client interface online. Game launching is not available in this build yet.");
  const [showProfile, setShowProfile] = useState(false);
  const toggle = (name: string) => {
    const next = enabled.includes(name) ? enabled.filter(x => x !== name) : [...enabled, name];
    setEnabled(next);
    setProfiles(current => current.map(p => p.id === selectedProfileId ? { ...p, enabledMods: next } : p));
  };
  const changeVersion = (nextVersion: string) => {
    setVersion(nextVersion);
    setProfiles(current => current.map(p => p.id === selectedProfileId ? { ...p, version: nextVersion } : p));
  };
  const selectProfile = (id: string, supplied?: GameProfile) => {
    const next = supplied ?? profiles.find(p => p.id === id);
    if (!next) return;
    setSelectedProfileId(id);
    setVersion(next.version);
    setEnabled(next.enabledMods);
  };
  return <div className="shell">
    <aside className="sidebar">
      <div className="brand"><div className="brand-mark">H</div><div><b>HyPeR</b><span>CLIENT</span></div></div>
      <div className="nav-label">WORKSPACE</div>
      <nav>{nav.map(({name, icon: Icon}) => <button key={name} className={page === name ? "nav-item active" : "nav-item"} onClick={() => setPage(name)}><Icon size={18}/><span>{name}</span>{name === "Mods" && <i>5</i>}</button>)}</nav>
      <div className="sidebar-bottom"><div className="status"><span className="status-dot"/> LAUNCHER ONLINE</div><div className="side-version">HYPER CLIENT <span>v0.1.0</span></div></div>
    </aside>
    <main className="main">
      <header className="topbar" data-tauri-drag-region><div className="crumb" data-tauri-drag-region>Workspace <span>/</span> <b>{page}</b></div><div className="top-actions"><button className="icon-btn" title="Help" aria-label="Help"><CircleHelp size={18}/></button><button className="profile-pill" onClick={() => setShowProfile(!showProfile)}><div className="avatar">H</div><span>{profile}</span><ChevronDown size={14}/></button>{showProfile && <div className="profile-menu">{profiles.map(p => <button key={p.id} onClick={() => {selectProfile(p.id);setShowProfile(false)}}>{p.name} profile</button>)}</div>}<div className="window-controls"><button className="window-control" title="Minimize" aria-label="Minimize window" onClick={() => { void getCurrentWindow().minimize(); }}><Minus size={15}/></button><button className="window-control" title="Maximize or restore" aria-label="Maximize or restore window" onClick={() => { void getCurrentWindow().toggleMaximize(); }}><Square size={13}/></button><button className="window-control close" title="Close" aria-label="Close window" onClick={() => { void getCurrentWindow().close(); }}><X size={15}/></button></div></div></header>
      <div className="content">
        {page === "Home" && <><div className="welcome"><div><div className="eyebrow"><Sparkles size={14}/> ONE LAUNCHER. EVERY PLAYSTYLE.</div><h1>Ready to <span>play?</span></h1><p>A launcher for every adventure, with a special focus on smooth, competitive PvP.</p></div><div className="build-tag"><span/> EARLY ACCESS BUILD</div></div>
          <div className="hero-grid"><section className="launch-card"><div className="card-glow"/><div className="launch-top"><span className="tiny-label">CURRENT CONFIGURATION</span><span className="loader-chip"><span/> VANILLA</span></div><div className="minecraft-art"><div className="cube cube-one"/><div className="cube cube-two"/><div className="cube cube-three"/><div className="terrain"/></div><div className="launch-info"><div><h2>Minecraft Java</h2><p><span className="green-dot"/> Ready to configure</p></div><div className="version-select"><label>VERSION</label><select value={version} onChange={e => changeVersion(e.target.value)}>{versions.slice(0, 100).map(v => <option key={v}>{v}</option>)}</select></div></div><button className="launch-button" disabled={buildingLaunchPlan || preparingVersion || verifyingVersion} onClick={async () => { setVerifyingVersion(true); setVerifiedVersion(null); try { const metadata = await invoke<{id:string; mainClass?:string; javaVersion?:{majorVersion?:number}; downloads?:{client?:{size?:number;sha1?:string}}}>( "fetch_minecraft_version_details", {versionId:version} ); setVerifiedVersion(version); const java = metadata.javaVersion?.majorVersion ? " Java " + metadata.javaVersion.majorVersion : ""; const clientSize = metadata.downloads?.client?.size ? " Client JAR: " + (metadata.downloads.client.size / 1048576).toFixed(1) + " MB." : ""; setNotice("Official Mojang metadata verified for Minecraft " + metadata.id + "." + java + clientSize + " Game files are not installed or launched yet."); } catch (error) { setNotice("Version verification failed: " + String(error)); } finally { setVerifyingVersion(false); } }}><ShieldCheck size={18}/> {verifyingVersion ? "VERIFYING VERSION..." : "VERIFY SELECTED VERSION"}</button><button className="launch-button" disabled={preparingVersion || verifyingVersion || installingBaseClient || resolvingLibraries || downloadingLibraries || downloadingAssets || extractingNatives || installingJava} onClick={async () => { setPreparingVersion(true); try { const result = await invoke<{message:string}>("prepare_minecraft_version", {versionId:version}); setVerifiedVersion(version); setNotice(result.message); } catch (error) { setNotice("Minecraft preparation failed: " + String(error)); } finally { setPreparingVersion(false); } }}>{preparingVersion ? "PREPARING MINECRAFT..." : "PREPARE SELECTED VERSION"}</button><button className="outline-button" disabled={buildingLaunchPlan || preparingVersion || verifyingVersion || installingBaseClient || resolvingLibraries || downloadingLibraries || downloadingAssets || extractingNatives || installingJava} onClick={async () => { setBuildingLaunchPlan(true); try { const result = await invoke<{message:string; classpath_entry_count:number; native_library_count:number}>("build_launch_plan", {versionId:version, profileId:selectedProfileId, memoryMb:selectedProfile?.memoryMb ?? 4096}); setNotice(result.message + " Classpath entries: " + result.classpath_entry_count + ". Native libraries: " + result.native_library_count + "."); } catch (error) { setNotice("Launch configuration check failed: " + String(error)); } finally { setBuildingLaunchPlan(false); } }}>{buildingLaunchPlan ? "CHECKING LAUNCH CONFIGURATION..." : "VERIFY LAUNCH CONFIGURATION"}</button><button className="outline-button" disabled={buildingLaunchPlan || preparingVersion || installingBaseClient || verifyingVersion || resolvingLibraries} onClick={async () => { setInstallingBaseClient(true); try { const result = await invoke<string>("install_vanilla_client", {versionId:version}); setNotice(result); setVerifiedVersion(version); } catch (error) { setNotice("Base client installation failed: " + String(error)); } finally { setInstallingBaseClient(false); } }}>{installingBaseClient ? "INSTALLING CLIENT JAR..." : "INSTALL VERIFIED CLIENT JAR"}</button><button className="outline-button" disabled={buildingLaunchPlan || preparingVersion || resolvingLibraries || verifyingVersion || installingBaseClient} onClick={async () => { setResolvingLibraries(true); try { const result = await invoke<{library_count:number; skipped_library_count:number; libraries:{native?:boolean}[]}>("resolve_minecraft_libraries", {versionId:version}); const nativeCount = result.libraries.filter(item => item.native).length; setNotice("Resolved " + result.library_count + " official library artifacts for Minecraft " + version + " (" + nativeCount + " native archives). " + result.skipped_library_count + " libraries excluded by platform rules. Downloads are not installed yet."); } catch (error) { setNotice("Library resolution failed: " + String(error)); } finally { setResolvingLibraries(false); } }}>{resolvingLibraries ? "RESOLVING LIBRARIES..." : "RESOLVE GAME LIBRARIES"}</button><button className="outline-button" disabled={buildingLaunchPlan || preparingVersion || downloadingLibraries || resolvingLibraries || verifyingVersion || installingBaseClient} onClick={async () => { setDownloadingLibraries(true); try { const result = await invoke<{installed_count:number; already_valid_count:number; legacy_unverified_count:number; message:string}>("download_minecraft_libraries", {versionId:version}); setNotice(result.message + " Legacy artifacts without published SHA-1 checksums are reported separately."); } catch (error) { setNotice("Library download failed: " + String(error)); } finally { setDownloadingLibraries(false); } }}>{downloadingLibraries ? "DOWNLOADING LIBRARIES..." : "DOWNLOAD & VERIFY LIBRARIES"}</button><button className="outline-button" disabled={buildingLaunchPlan || preparingVersion || downloadingAssets || downloadingLibraries || resolvingLibraries || verifyingVersion || installingBaseClient} onClick={async () => { setDownloadingAssets(true); try { const result = await invoke<{downloaded_count:number; already_valid_count:number; asset_count:number; message:string}>("download_minecraft_assets", {versionId:version}); setNotice(result.message); } catch (error) { setNotice("Asset installation failed: " + String(error)); } finally { setDownloadingAssets(false); } }}>{downloadingAssets ? "DOWNLOADING ASSETS..." : "DOWNLOAD & VERIFY ASSETS"}</button><button className="outline-button" disabled={buildingLaunchPlan || preparingVersion || extractingNatives || downloadingAssets || downloadingLibraries || resolvingLibraries || verifyingVersion || installingBaseClient} onClick={async () => { setExtractingNatives(true); try { const result = await invoke<string>("extract_minecraft_natives", {versionId:version}); setNotice(result); } catch (error) { setNotice("Native extraction failed: " + String(error)); } finally { setExtractingNatives(false); } }}>{extractingNatives ? "EXTRACTING NATIVES..." : "EXTRACT NATIVE LIBRARIES"}</button><button className="outline-button" disabled={buildingLaunchPlan || preparingVersion || installingJava || extractingNatives || downloadingAssets || downloadingLibraries || resolvingLibraries || verifyingVersion || installingBaseClient} onClick={async () => { setInstallingJava(true); try { const result = await invoke<{managed:boolean; major:number; java_path:string; message:string}>("ensure_java_runtime", {versionId:version}); setNotice(result.message); } catch (error) { setNotice("Java runtime setup failed: " + String(error)); } finally { setInstallingJava(false); } }}>{installingJava ? "CHECKING JAVA RUNTIME..." : "DETECT / INSTALL JAVA RUNTIME"}</button><div className="launch-foot"><ShieldCheck size={14}/> {verifiedVersion === version ? "Official version metadata verified" : "Verify official Mojang metadata before installation"} <span>•</span> Microsoft sign-in and game launching are not implemented yet</div></section>
          <div className="right-stack"><section className="mini-card account-card"><div className="mini-head"><span className="mini-icon"><UserRound size={17}/></span><span>ACCOUNT</span><span className="pending">NOT CONNECTED</span></div><h3>Welcome, player.</h3><p>Connect your Microsoft account to access your Minecraft profile.</p><button className="outline-button" onClick={() => setNotice("Microsoft OAuth is not wired up yet. No credentials are requested or stored by this prototype.")}>Connect Microsoft <Plus size={15}/></button></section><section className="mini-card stats-card"><div className="mini-head"><span className="mini-icon"><Gauge size={17}/></span><span>CLIENT STATUS</span></div><div className="stat-row"><div><small>SELECTED MODS</small><strong>{enabled.length}</strong></div><div><small>GAME VERSION</small><strong>{version}</strong></div></div><div className="progress-line"><span/></div><small className="muted">{manifestState}</small></section></div></div>
          <div className="section-heading"><div><h2>Choose your playstyle</h2><p>One launcher for competitive matches, survival worlds, and everything between.</p></div><button className="text-button" onClick={() => setPage("Profiles")}>Explore profiles <span>→</span></button></div><div className="quick-grid"><button className="quick-card" onClick={() => {selectProfile("pvp");setPage("Profiles")}}><div className="quick-icon purple"><Gamepad2/></div><b>PvP setup</b><span>Your competitive profile</span></button><button className="quick-card" onClick={() => {selectProfile("survival");setPage("Profiles")}}><div className="quick-icon blue"><Wifi/></div><b>Survival &amp; SMP</b><span>Your worlds and communities</span></button><button className="quick-card" onClick={() => setPage("Mods")}><div className="quick-icon pink"><SlidersHorizontal/></div><b>Performance mods</b><span>Fine-tune your gameplay</span></button></div>
        </>}
        {page === "Mods" && <><div className="page-title"><div><div className="eyebrow">CUSTOMIZE YOUR GAME</div><h1>Mod <span>Library</span></h1><p>Choose the tools that shape your Minecraft experience.</p></div><button className="primary-small" onClick={async () => { const searchVersion = version; setRemoteLoading(true); setRemoteMods([]); setRemoteModsVersion(null); try { const result = await invoke<{hits?: {project_id:string; title:string; description:string; downloads:number; slug:string}[]}>("search_modrinth_mods", {query: query || "performance", gameVersion: searchVersion, loader: "fabric"}); setRemoteMods(result.hits ?? []); setRemoteModsVersion(searchVersion); setNotice("Loaded " + (result.hits?.length ?? 0) + " Modrinth results for Minecraft " + searchVersion + ". Select Install to add a compatible Fabric file to your mods folder."); } catch (e) { setNotice("Modrinth search failed: " + String(e)); } finally { setRemoteLoading(false); } }}><Plus size={16}/> {remoteLoading ? "Searching..." : "Browse Modrinth"}</button></div><div className="searchbar"><Search size={17}/><input value={query} onChange={e => setQuery(e.target.value)} placeholder="Filter featured mods..."/></div><div className="mod-list">{mods.filter(m => (m.name+" "+m.desc+" "+m.tag).toLowerCase().includes(query.toLowerCase())).map(m => <div className="mod-row" key={m.name}><div className="mod-symbol"><Box size={19}/></div><div className="mod-copy"><b>{m.name}</b><span>{m.desc}</span></div><span className="tag">{m.tag}</span><button aria-label={"Toggle "+m.name} className={enabled.includes(m.name)?"toggle on":"toggle"} onClick={() => toggle(m.name)}><i/></button></div>)}</div>{remoteMods.length > 0 && remoteModsVersion === version && <><h2 className="remote-heading">Modrinth results</h2><div className="mod-list">{remoteMods.map(m => <div className="mod-row" key={m.project_id}><div className="mod-symbol"><Globe2 size={19}/></div><div className="mod-copy"><b>{m.title}</b><span>{m.description}</span></div><span className="tag">{m.downloads.toLocaleString()} downloads</span><button className="primary-small" disabled={installingMod === m.project_id} onClick={async () => { setInstallingMod(m.project_id); try { const result = await invoke<string>("install_modrinth_mod", {projectId:m.project_id, gameVersion:version, loader:"fabric", profileId:selectedProfileId}); setNotice(result); } catch (e) { setNotice("Mod installation failed: " + String(e)); } finally { setInstallingMod(null); } }}>{installingMod === m.project_id ? "Installing..." : "Install"}</button></div>)}</div></>}<InstalledModsPanel profileId={selectedProfileId} onNotice={setNotice}/><p className="notice">Featured mod switches are local selections only; they do not install files. Modrinth Install downloads one compatible Fabric JAR into the shared Minecraft mods folder. Each profile saves its own mod selection; the future launch engine must apply that selection. Required dependencies are not resolved automatically yet.</p></>}
        {page === "Modpacks" && <PagePlaceholder icon={<Download/>} title="Modpacks" desc="Import, export, and manage complete modded Minecraft setups." action="Import modpack" onAction={() => setNotice("Modpack import will be enabled with the profile and file validation service.")}/>}
        {page === "Servers" && <ServerManager onNotice={setNotice}/>}
        {page === "Profiles" && <ProfileManager profiles={profiles} setProfiles={setProfiles} selectedProfileId={selectedProfileId} onSelect={selectProfile} versions={versions} onNotice={setNotice}/>}
        {page === "Settings" && <SetupPage version={version} profileId={selectedProfileId} onNotice={setNotice}/> }
        {page === "Credits" && <CreditsPage/>}
        <div className="notice-bar"><Activity size={15}/><span>{notice}</span><button onClick={() => setNotice("HyPeR Client interface online. Game launching is not available in this build yet.")}>Dismiss</button></div>
        <footer><span>HyPeR Client <b>•</b> Built for your next adventure.</span><span><span className="green-dot"/> Launcher interface online</span></footer>
      </div>
    </main>
  </div>;
}

type GameProfile = { id: string; name: string; version: string; enabledMods: string[]; memoryMb: number };

function ProfileManager({profiles,setProfiles,selectedProfileId,onSelect,versions,onNotice}:{profiles:GameProfile[];setProfiles:React.Dispatch<React.SetStateAction<GameProfile[]>>;selectedProfileId:string;onSelect:(id:string, profile?:GameProfile)=>void;versions:string[];onNotice:(message:string)=>void}) {
  const [newName,setNewName] = useState("");
  const selected = profiles.find(p => p.id === selectedProfileId) ?? profiles[0];
  const [nameDraft,setNameDraft] = useState(selected?.name ?? "");
  useEffect(() => setNameDraft(selected?.name ?? ""), [selected?.id, selected?.name]);
  const update = (id:string, patch:Partial<GameProfile>) => setProfiles(current => current.map(p => p.id === id ? {...p,...patch} : p));
  const commitName = () => {
    if (!selected) return;
    const name = nameDraft.trim();
    if (!name) {
      setNameDraft(selected.name);
      onNotice("Profile names cannot be empty.");
      return;
    }
    if (profiles.some(p => p.id !== selected.id && p.name.trim().toLowerCase() === name.toLowerCase())) {
      setNameDraft(selected.name);
      onNotice("Another profile already uses that name.");
      return;
    }
    update(selected.id,{name});
    setNameDraft(name);
  };
  const create = () => {
    const name = newName.trim();
    if (!name) { onNotice("Enter a name for the new profile."); return; }
    if (name.length > 40) { onNotice("Profile names must be 40 characters or fewer."); return; }
    if (profiles.length >= 50) { onNotice("A maximum of 50 profiles is supported."); return; }
    if (profiles.some(p => p.name.toLowerCase() === name.toLowerCase())) { onNotice("A profile with that name already exists."); return; }
    let id = "custom-" + Date.now().toString(36);
    while (profiles.some(p => p.id === id)) id += "-x";
    const created: GameProfile = {id,name,version:selected?.version ?? "1.21.4",enabledMods:[...(selected?.enabledMods ?? [])],memoryMb:selected?.memoryMb ?? 4096};
    setProfiles(current => [...current,created]);
    onSelect(id,created);
    setNewName("");
    onNotice("Created and saved the " + name + " profile.");
  };
  const remove = (id:string) => {
    if (profiles.length <= 1) { onNotice("At least one profile must remain."); return; }
    const next = profiles.filter(p => p.id !== id);
    setProfiles(next);
    if (selectedProfileId === id) onSelect(next[0].id);
    onNotice("Profile deleted. Other profiles were kept.");
  };
  if (!selected) return <div className="placeholder"><h1>No profiles found</h1><p>Create a profile to get started.</p></div>;
  return <div className="placeholder">
    <div className="placeholder-icon"><UserRound/></div>
    <div className="eyebrow">SAVED GAME CONFIGURATIONS</div>
    <h1>Game <span>Profiles</span></h1>
    <p>Profiles share downloaded Minecraft files while keeping their version, selected-mod preferences, and memory preference separate on this device.</p>
    <div className="mod-list">
      {profiles.map(p => <div className="mod-row" key={p.id}>
        <div className="mod-symbol"><Gamepad2 size={19}/></div>
        <div className="mod-copy"><b>{p.name}</b><span>Minecraft {p.version} · {p.enabledMods.length} selected mods · {p.memoryMb} MB RAM</span></div>
        <button className={p.id === selectedProfileId ? "primary-small" : "outline-button"} onClick={() => onSelect(p.id)}>{p.id === selectedProfileId ? "Selected" : "Switch"}</button>
        {!["default","pvp","survival"].includes(p.id) && <button className="outline-button" onClick={() => remove(p.id)}>Delete</button>}
      </div>)}
    </div>
    <div className="mod-list">
      <div className="mod-row"><div className="mod-copy"><b>Profile name</b><span>Names must be non-empty and unique</span></div><input aria-label="Profile name" maxLength={40} value={nameDraft} onChange={e => setNameDraft(e.target.value)} onBlur={commitName} onKeyDown={e => { if (e.key === "Enter") e.currentTarget.blur(); }}/></div>
      <div className="mod-row"><div className="mod-copy"><b>Minecraft version</b><span>Saved independently for this profile</span></div><select value={selected.version} onChange={e => update(selected.id,{version:e.target.value})}>{versions.map(v => <option key={v} value={v}>{v}</option>)}</select></div>
      <div className="mod-row"><div className="mod-copy"><b>Memory preference</b><span>Saved preference; runtime allocation is not connected yet</span></div><select value={selected.memoryMb} onChange={e => update(selected.id,{memoryMb:Number(e.target.value)})}><option value={2048}>2 GB</option><option value={3072}>3 GB</option><option value={4096}>4 GB</option><option value={6144}>6 GB</option><option value={8192}>8 GB</option></select></div>
      <div className="mod-row"><div className="mod-copy"><b>Quick mod selections</b><span>Saved profile preferences; manage installed JAR files in Mod Library</span></div><span className="tag">{selected.enabledMods.length} selected</span></div>
      {mods.map(m => <div className="mod-row" key={m.name}><div className="mod-copy"><b>{m.name}</b><span>{m.desc}</span></div><button className={selected.enabledMods.includes(m.name) ? "toggle on" : "toggle"} aria-label={"Toggle " + m.name} onClick={() => update(selected.id,{enabledMods:selected.enabledMods.includes(m.name) ? selected.enabledMods.filter(x => x !== m.name) : [...selected.enabledMods,m.name]})}><i/></button></div>)}
    </div>
    <div className="mod-row"><input aria-label="New profile name" placeholder="New profile name" maxLength={40} value={newName} onChange={e => setNewName(e.target.value)}/><button className="primary-small" disabled={profiles.length >= 50} onClick={create}><Plus size={16}/> Create profile</button></div>
    <div className="placeholder-note"><ShieldCheck size={16}/> Profiles share Minecraft game files. Version, memory, and mod selections are saved separately per profile. The launch engine must apply each profile's saved mod selection when Minecraft launching is implemented.</div>
  </div>;
}

function InstalledModsPanel({profileId,onNotice}:{profileId:string;onNotice:(message:string)=>void}) {
  const [items,setItems] = useState<{filename:string;enabled:boolean}[]>([]);
  const [loading,setLoading] = useState(true);
  const [busy,setBusy] = useState<string | null>(null);
  useEffect(() => {
    let active = true;
    setLoading(true);
    invoke<{filename:string;enabled:boolean}[]>("list_profile_mods",{profileId})
      .then(result => { if (active) setItems(result); })
      .catch(error => { if (active) onNotice("Could not list installed profile mods: " + String(error)); })
      .finally(() => { if (active) setLoading(false); });
    return () => { active = false; };
  }, [profileId,onNotice]);
  const changeState = async (item:{filename:string;enabled:boolean}) => {
    setBusy(item.filename);
    try {
      const result = await invoke<string>("set_profile_mod_enabled",{
        profileId,
        filename:item.filename,
        enabled:!item.enabled
      });
      setItems(current => current.map(entry => entry.filename === item.filename ? {...entry,enabled:!item.enabled} : entry));
      onNotice(result);
    } catch (error) {
      onNotice("Could not change mod state: " + String(error));
    } finally {
      setBusy(null);
    }
  };
  return <section className="installed-mods">
    <div className="section-heading"><div><h2>Installed in shared game directory</h2><p>Choose which installed JARs this profile should use. Shared files are never renamed or deleted.</p></div></div>
    {loading ? <p className="notice">Loading installed mods...</p> : items.length === 0 ? <p className="notice">No installed JAR mods were found in this profile yet.</p> :
      <div className="mod-list">{items.map(item => <div className="mod-row" key={item.filename}>
        <div className="mod-symbol"><Box size={19}/></div>
        <div className="mod-copy"><b>{item.filename}</b><span>{item.enabled ? "Selected for this profile" : "Not selected; shared file retained"}</span></div>
        <button className={item.enabled ? "toggle on" : "toggle"} aria-label={(item.enabled ? "Disable " : "Enable ") + item.filename} disabled={busy !== null} onClick={() => changeState(item)}><i/></button>
      </div>)}</div>}
  </section>;
}

function SetupPage({version,profileId,onNotice}:{version:string;profileId:string;onNotice:(message:string)=>void}) {
  const [java,setJava] = useState("Not checked");
  const [gameDir,setGameDir] = useState("Loading game directory...");
  const [busy,setBusy] = useState(false);
  const [fabric,setFabric] = useState("Not installed");
  useEffect(() => {
    let active = true;
    invoke<{available:boolean;version:string;major:number}>("detect_java")
      .then(v => { if (active) setJava(v.version + " (Java " + v.major + ")"); })
      .catch(e => { if (active) setJava(String(e)); });
    setGameDir("Loading profile directory...");
    invoke<string>("get_profile_game_directory", {profileId})
      .then(path => { if (active) setGameDir(path); })
      .catch(e => { if (active) setGameDir(String(e)); });
    return () => { active = false; };
  }, [profileId]);
  const install = async () => {
    setBusy(true);
    try {
      const result = await invoke<string>("install_fabric", {gameVersion:version,loaderVersion:null,profileId});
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
    <p>Check Java, locate the shared Minecraft directory, and install Fabric for the selected release.</p>
    <div className="mod-list">
      <div className="mod-row"><div className="mod-symbol"><Activity size={19}/></div><div className="mod-copy"><b>Java runtime</b><span>{java}</span></div></div>
      <div className="mod-row"><div className="mod-symbol"><Box size={19}/></div><div className="mod-copy"><b>Shared Minecraft directory</b><span>{gameDir}</span></div></div>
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
