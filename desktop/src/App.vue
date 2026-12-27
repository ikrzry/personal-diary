<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { computed, onMounted, ref } from 'vue'

const now = new Date()
const today = new Intl.DateTimeFormat('zh-CN', { dateStyle: 'full' }).format(now)
const month = String(now.getMonth() + 1).padStart(2, '0')
const day = String(now.getDate()).padStart(2, '0')
const date = `${now.getFullYear()}-${month}-${day}`

const body = ref('')
const savedBody = ref('')
const loading = ref(true)
const saving = ref(false)
const loadError = ref('')
const saveError = ref('')
const saved = ref(false)

const dirty = computed(() => body.value !== savedBody.value)

onMounted(async () => {
  try {
    const entry = await invoke<{ date: string; body: string } | null>('load_entry', { date })
    body.value = entry?.body ?? ''
    savedBody.value = body.value
  } catch (error) {
    loadError.value = `读取失败：${String(error)}`
  } finally {
    loading.value = false
  }
})

async function save() {
  saving.value = true
  saveError.value = ''
  try {
    await invoke('save_entry', { date, body: body.value })
    savedBody.value = body.value
    saved.value = true
  } catch (error) {
    saveError.value = `保存失败：${String(error)}`
  } finally {
    saving.value = false
  }
}
</script>


<template>
  <main class="diary">
    <aside class="sidebar">
      <h2>私人日记</h2>
      <p class="selected">今天</p>
    </aside>

    <section class="editor">
      <h1>{{ today }}</h1>
      <p v-if="loading">正在读取日记…</p>
      <p v-if="loadError" role="alert">{{ loadError }}</p>

      <textarea
          v-model="body"
          :disabled="loading || saving || !!loadError"
          aria-label="日记正文"
          placeholder="写下今天的事…"
      />

      <button
          type="button"
          :disabled="loading || saving || !!loadError || !dirty || !body.trim()"
          @click="save"
      >
        {{ saving ? '正在保存…' : '保存' }}
      </button>
      <span v-if="dirty"> 有未保存修改</span>
      <span v-else-if="saved"> 已保存</span>
      <p v-if="saveError" role="alert">{{ saveError }}</p>
    </section>
  </main>
</template>

<style>
body {
  margin: 0;
  color: #262821;
  font-family: "Microsoft YaHei", sans-serif;
}

.diary {
  display: grid;
  grid-template-columns: 220px 1fr;
  min-height: 100vh;
  background: #fcfaf5;
}

.sidebar {
  padding: 24px;
  border-right: 1px solid #dedad0;
  background: #f4f0e7;
}

.selected {
  padding: 12px;
  border-radius: 6px;
  background: #dbe3d6;
  color: #305748;
}

.editor {
  padding: 32px;
}

textarea {
  box-sizing: border-box;
  width: 100%;
  min-height: 240px;
  padding: 16px;
  border: 1px solid #dedad0;
  border-radius: 6px;
  background: transparent;
  color: inherit;
  font: inherit;
  line-height: 1.7;
  resize: vertical;
}
</style>