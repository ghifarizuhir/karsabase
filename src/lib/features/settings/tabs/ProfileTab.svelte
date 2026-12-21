<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { appSettings, updateSettings } from "$lib/settings.svelte";

  let profileInitial = $derived.by(() => {
    const name = appSettings.profileName.trim();
    return name ? name.charAt(0).toUpperCase() : "U";
  });
</script>

          <div class="page-heading">
            <h2>Profile</h2>
            <p class="page-desc">
              Your name and avatar shown across your spaces on this device.
            </p>
          </div>

          <div class="identity-card">
            <div class="identity-avatar round" aria-hidden="true">
              {profileInitial}
            </div>
            <div class="identity-info">
              <div class="identity-name-row">
                <span class="identity-name">{appSettings.profileName}</span>
                <span class="status-pill">On this device</span>
              </div>
              <span class="identity-sub">
                {appSettings.profileEmail || "No email added · Saved on this device"}
              </span>
            </div>
          </div>

          <section class="section">
            <div class="section-head">
              <h3>Profile details</h3>
            </div>
            <div class="profile-grid">
              <label class="profile-field">
                <span class="profile-field-label">Display name</span>
                <input
                  type="text"
                  class="profile-input"
                  value={appSettings.profileName}
                  placeholder="Local User"
                  oninput={(e) =>
                    updateSettings({
                      profileName: (e.currentTarget as HTMLInputElement).value,
                    })}
                />
              </label>
              <label class="profile-field">
                <span class="profile-field-label">Email (optional)</span>
                <input
                  type="email"
                  class="profile-input"
                  value={appSettings.profileEmail}
                  placeholder="you@example.com"
                  oninput={(e) =>
                    updateSettings({
                      profileEmail: (e.currentTarget as HTMLInputElement).value,
                    })}
                />
              </label>
            </div>
          </section>

          <div class="kv-note">
            <Icon name="info" size={14} />
            <span>Saved automatically on this device. No sign-in required.</span>
          </div>

<style>
  .profile-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    padding: 16px;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
  }

  @media (max-width: 640px) {
    .profile-grid {
      grid-template-columns: 1fr;
    }
  }

  .profile-field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .profile-field-label {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .profile-input {
    width: 100%;
    padding: 9px 12px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
    color: var(--text-primary);
    font: inherit;
    font-size: 14px;
  }

  .profile-input:focus {
    outline: none;
    border-color: var(--accent-blue);
  }

  .kv-note {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--text-secondary);
    padding: 2px 2px 0;
  }
</style>
