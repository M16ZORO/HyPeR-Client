// HyPeR Client project code/configuration developed with assistance from ChatGPT (OpenAI). Third-party tools retain their own authorship and licenses.
import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Compass, Plus, Server, Trash2 } from "lucide-react";

type SavedServer = {
  id: string;
  name: string;
  address: string;
};

export default function ServerManager({ onNotice }: { onNotice: (message: string) => void }) {
  const [servers, setServers] = useState<SavedServer[]>([]);
  const [name, setName] = useState("");
  const [address, setAddress] = useState("");
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [deleting, setDeleting] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    invoke<SavedServer[]>("list_servers")
      .then(result => {
        if (active) setServers([...result].sort((left, right) => left.name.localeCompare(right.name)));
      })
      .catch(error => {
        if (active) onNotice("Could not load saved servers: " + String(error));
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, [onNotice]);

  const addServer = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (saving) return;
    setSaving(true);
    try {
      const created = await invoke<SavedServer>("save_server", {
        name: name.trim(),
        address: address.trim()
      });
      setServers(current => [...current, created].sort((left, right) => left.name.localeCompare(right.name)));
      setName("");
      setAddress("");
      onNotice("Saved " + created.name + " to your server list.");
    } catch (error) {
      onNotice("Could not save server: " + String(error));
    } finally {
      setSaving(false);
    }
  };

  const removeServer = async (server: SavedServer) => {
    if (deleting) return;
    setDeleting(server.id);
    try {
      const result = await invoke<string>("delete_server", { serverId: server.id });
      setServers(current => current.filter(item => item.id !== server.id));
      onNotice(result);
    } catch (error) {
      onNotice("Could not remove saved server: " + String(error));
    } finally {
      setDeleting(null);
    }
  };

  return <div className="placeholder">
    <div className="placeholder-icon"><Compass/></div>
    <div className="eyebrow">MULTIPLAYER SHORTCUTS</div>
    <h1>Server <span>Manager</span></h1>
    <p>Save your favorite Minecraft Java servers locally. Server entries stay on this device and are not uploaded.</p>
    <form className="mod-list" onSubmit={addServer}>
      <div className="mod-row">
        <div className="mod-symbol"><Server size={19}/></div>
        <div className="mod-copy"><b>Server name</b><span>Choose a label you will recognize</span></div>
        <input aria-label="Server name" maxLength={48} required value={name} onChange={event => setName(event.target.value)} placeholder="My SMP server"/>
      </div>
      <div className="mod-row">
        <div className="mod-symbol"><Compass size={19}/></div>
        <div className="mod-copy"><b>Server address</b><span>Hostname, IPv4, or IPv6 with optional port</span></div>
        <input aria-label="Server address" maxLength={255} required value={address} onChange={event => setAddress(event.target.value)} placeholder="play.example.com:25565"/>
      </div>
      <div className="mod-row">
        <div className="mod-copy"><b>Saved server list</b><span>Up to 100 server shortcuts</span></div>
        <button className="primary-small" type="submit" disabled={saving || !name.trim() || !address.trim()}><Plus size={16}/>{saving ? "Saving..." : "Add server"}</button>
      </div>
    </form>
    <div className="mod-list">
      {loading ? <p className="notice">Loading saved servers...</p> : servers.length === 0 ? <p className="notice">No saved servers yet. Add one above.</p> :
        servers.map(server => <div className="mod-row" key={server.id}>
          <div className="mod-symbol"><Server size={19}/></div>
          <div className="mod-copy"><b>{server.name}</b><span>{server.address}</span></div>
          <button className="outline-button" type="button" disabled={deleting !== null} aria-label={"Remove " + server.name} onClick={() => removeServer(server)}><Trash2 size={15}/>{deleting === server.id ? "Removing..." : "Remove"}</button>
        </div>)}
    </div>
    <div className="placeholder-note">Server saving and removal are implemented. Direct multiplayer launching will be connected after authenticated game launching is complete.</div>
  </div>;
}
