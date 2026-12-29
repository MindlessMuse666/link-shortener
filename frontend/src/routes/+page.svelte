<script lang="ts">
    const BACKEND_URL = 'http://localhost:3000';

    let url = $state('');
    let alias = $state('');
    let shortCode = $state('');
    let error = $state('');
    let loading = $state(false);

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
</script>

<main>
    <h1>Сокращатель ссылок</h1>

    <form onsubmit={createLink}>
        <label>
            Ссылка
            <input type="url"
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

        <button type="submit" disabled={loading || !url.trim()}>
            {loading ? 'Создаём...' : 'Сократить'}
        </button>
    </form>

    {#if error}
        <p class="error">{error}</p>
    {/if}

    {#if shortCode}
        <div class="result">
            <p>Готово! Короткая ссылка:</p>
            <a href={`${BACKEND_URL}/${shortCode}`} target="_blank" rel="noopener">
                {`${BACKEND_URL}/${shortCode}`}
            </a>
        </div>
    {/if}
</main>
