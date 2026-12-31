<script lang="ts">
    import {onMount} from "svelte";

    const BACKEND_URL = 'http://localhost:3000';

    let url = $state('');
    let alias = $state('');
    let shortCode = $state('');
    let links = $state<Array<{
        id: number;
        original_url: string;
        short_code: string;
        click: number;
    }>>([]);
    let loading = $state(false);
    let linksLoading = $state(false);

    let error = $state('');
    let urlError = $derived(
        url.trim().length === 0
            ? 'Введите ссылку'
            : !url.includes('.') && !url.includes('://')
                ? 'Похоже, это не ссылка'
                : ''
    );

    type ApiResponse =
        | { short_code: string }
        | { error: string };

    async function createLink(e: SubmitEvent) {
        e.preventDefault();
        error = '';
        shortCode = '';
        loading = true;

        try {
            const body: { url: string; alias?: string } = {url: url.trim()};
            if (alias.trim()) {
                body.alias = alias.trim();
            }

            const res = await fetch('/api/links', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify(body),
            });

            const data: ApiResponse = await res.json();
            if ('error' in data) {
                error = data.error;
                return;
            }

            shortCode = data.short_code;
        } catch {
            error = 'server unavailable';
        } finally {
            loading = false;
        }
    }

    async function loadLinks() {
        linksLoading = true;

        try {
            const res = await fetch('api/links');
            links = await res.json();
        } catch {
            error = 'failed to load links list';
        } finally {
            linksLoading = false;
        }
    }

    onMount(loadLinks)
</script>

<main>
    <h1>Сокращатель ссылок</h1>

    <form onsubmit={createLink}>
        <label>
            Ссылка
            <input type="text"
                   bind:value={url}
                   required
                   placeholder="Введите ссылку для сокращения"
                   disabled={loading}
            />
        </label>

        <label>
            Алиас (необязательно)
            <input type="text"
                   bind:value={alias}
                   placeholder="Введите алиас для ссылки"
                   disabled={loading}
            />
        </label>

        <button type="submit" disabled={loading || urlError !== ''}>
            {loading ? 'Создаём...' : 'Сократить'}
        </button>
    </form>

    {#if error}
        <p class="error">{error}</p>
    {/if}

    {#if urlError}
        <p class="error">{urlError}</p>
    {/if}

    {#if shortCode}
        <div class="result">
            <p>Готово! Короткая ссылка:</p>
            <a href={`${BACKEND_URL}/${shortCode}`} target="_blank" rel="noopener">
                {`${BACKEND_URL}/${shortCode}`}
            </a>
        </div>
    {/if}

    <section class="links">
        <h2>Все ссылки</h2>

        {#if linksLoading}
            <p>Загружаем...</p>
        {:else if links.length === 0}
            <p>Пока нет ни одной ссылки.</p>
        {:else}
            <ul>
                {#each links as link (link.id)}
                    <li class="link-item">
                        <a href={`${BACKEND_URL}/${link.short_code}`}
                           target="_blank"
                           rel="noopener"
                        >
                            {BACKEND_URL}/{link.short_code}
                        </a>

                        <span class="clicks">{link.click} кликов</span>
                        <span class="original">{link.original_url}</span>
                    </li>
                {/each}
            </ul>
        {/if}
    </section>
</main>
