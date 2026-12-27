<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { computed, onMounted, onUnmounted, ref } from 'vue'

type DiaryEntry = { date: string; body: string }
type DiarySummary = { date: string; preview: string }

const now = new Date()
const month = String(now.getMonth() + 1).padStart(2, '0')
const day = String(now.getDate()).padStart(2, '0')
const todayDate = `${now.getFullYear()}-${month}-${day}`
const dateFormat = new Intl.DateTimeFormat('zh-CN', { dateStyle: 'full' })

const selectedDate = ref(todayDate)
const pendingDate = ref<string | null>(null)
const entries = ref<DiarySummary[]>([])
const body = ref('')
const savedBody = ref('')
const entryLoaded = ref(false)
const historyLoaded = ref(false)
const loading = ref(false)
const saving = ref(false)
const deleting = ref(false)
const entryExists = ref(false)
const confirmingDelete = ref(false)
const loadError = ref('')
const historyError = ref('')
const searchText = ref('')
const activeQuery = ref('')
const historyLoading = ref(false)
let historyRequestId = 0
const saveError = ref('')
const deleteError = ref('')
const showBackup = ref(false)
const backupMode = ref<'export' | 'restore' | null>(null)
const backupMessage = ref('')
const backupError = ref('')
const closeRequested = ref(false)
const closeError = ref('')
let unlistenClose: (() => void) | undefined
let disposed = false

const heading = computed(() =>
  dateFormat.format(new Date(`${selectedDate.value}T00:00:00`)),
)
const busy = computed(() => loading.value || saving.value || deleting.value || backupMode.value !== null)
const dirty = computed(() => body.value !== savedBody.value)
const canSave = computed(() =>
  entryLoaded.value && !busy.value && pendingDate.value === null
  && !confirmingDelete.value && !closeRequested.value
  && dirty.value && !!body.value.trim(),
)

async function refreshHistory() {
  const requestId = ++historyRequestId
  historyLoading.value = true
  historyError.value = ''

  try {
    const result = await invoke<DiarySummary[]>('list_entries', {
      query: activeQuery.value,
    })

    if (requestId === historyRequestId) {
      entries.value = result
      historyLoaded.value = true
    }
  } catch (error) {
    if (requestId === historyRequestId) {
      historyError.value = `读取历史失败：${String(error)}`
    }
  } finally {
    if (requestId === historyRequestId) {
      historyLoading.value = false
    }
  }
}

function applySearch() {
  activeQuery.value = searchText.value.trim()
  void refreshHistory()
}

function clearSearch() {
  searchText.value = ''
  applySearch()
}

async function loadEntry(date: string) {
  loading.value = true
  loadError.value = ''
  try {
    const entry = await invoke<DiaryEntry | null>('load_entry', { date })
    selectedDate.value = date
    body.value = entry?.body ?? ''
    savedBody.value = body.value
    entryLoaded.value = true
    entryExists.value = entry !== null
    saveError.value = ''
    deleteError.value = ''
  } catch (error) {
    loadError.value = `无法打开 ${date}：${String(error)}`
  } finally {
    loading.value = false
  }
}

function requestDate(date: string) {
  if (busy.value || confirmingDelete.value || closeRequested.value || !date) {
    return
  }
  if (entryLoaded.value && date === selectedDate.value) {
    return
  }
  if (dirty.value) {
    pendingDate.value = date
    return
  }
  void loadEntry(date)
}

function selectFromCalendar(event: Event) {
  const input = event.currentTarget as HTMLInputElement
  const date = input.value
  input.value = selectedDate.value
  requestDate(date)
}

function confirmDateChange() {
  const date = pendingDate.value
  pendingDate.value = null
  if (date !== null) {
    void loadEntry(date)
  }
}

async function save() {
  if (!canSave.value) {
    return
  }

  const text = body.value
  saving.value = true
  saveError.value = ''
  try {
    await invoke('save_entry', { date: selectedDate.value, body: text })
    savedBody.value = text
    entryExists.value = true
    await refreshHistory()
  } catch (error) {
    saveError.value = `保存失败：${String(error)}`
  } finally {
    saving.value = false
  }
}

function requestDelete() {
  if (!entryExists.value || busy.value || pendingDate.value !== null || closeRequested.value) {
    return
  }

  deleteError.value = ''
  confirmingDelete.value = true
}

async function deleteEntry() {
  if (!confirmingDelete.value || !entryExists.value || busy.value) {
    return
  }

  deleting.value = true
  deleteError.value = ''
  try {
    await invoke('delete_entry', { date: selectedDate.value })
    body.value = ''
    savedBody.value = ''
    entryExists.value = false
    confirmingDelete.value = false
    saveError.value = ''
    await refreshHistory()
  } catch (error) {
    deleteError.value = `删除失败：${String(error)}`
  } finally {
    deleting.value = false
  }
}

async function exportBackup() {
  if (busy.value || closeRequested.value) {
    return
  }
  backupMode.value = 'export'
  backupError.value = ''
  backupMessage.value = ''
  try {
    if (await invoke<boolean>('export_backup')) {
      backupMessage.value = '备份已导出'
    }
  } catch (error) {
    backupError.value = String(error)
  } finally {
    backupMode.value = null
  }
}

async function restoreBackup() {
  if (busy.value || dirty.value || closeRequested.value) {
    return
  }
  backupMode.value = 'restore'
  backupError.value = ''
  backupMessage.value = ''
  try {
    const imported = await invoke<number | null>('restore_backup')
    if (imported !== null) {
      searchText.value = ''
      activeQuery.value = ''
      backupMessage.value = `已恢复 ${imported} 篇日记`
      await loadEntry(selectedDate.value)
      await refreshHistory()
    }
  } catch (error) {
    backupError.value = String(error)
  } finally {
    backupMode.value = null
  }
}

async function confirmClose() {
  if (busy.value) {
    return
  }
  closeError.value = ''
  try {
    await getCurrentWindow().destroy()
  } catch (error) {
    closeError.value = `无法关闭窗口：${String(error)}`
  }
}

onMounted(() => {
  void getCurrentWindow().onCloseRequested((event) => {
    if (dirty.value || busy.value) {
      event.preventDefault()
      closeRequested.value = true
      closeError.value = ''
    }
  }).then((unlisten) => {
    if (disposed) {
      unlisten()
    } else {
      unlistenClose = unlisten
    }
  }).catch((error) => {
    closeError.value = `无法启用关窗提示：${String(error)}`
  })

  void loadEntry(todayDate)
  void refreshHistory()
})

onUnmounted(() => {
  disposed = true
  unlistenClose?.()
})
</script>

<template>
  <main class="diary">
    <aside class="sidebar" aria-label="日记历史">
      <h2>私人日记</h2>
      <form class="date-tools history-search" @submit.prevent="applySearch">
        <input
          v-model="searchText"
          type="search"
          aria-label="搜索日记正文"
          placeholder="搜索正文"
        />
        <button type="submit">搜索</button>
        <button v-if="searchText || activeQuery" type="button" @click="clearSearch">
          清除搜索
        </button>
      </form>
      <div class="date-tools">
        <button type="button" :disabled="busy || confirmingDelete" @click="requestDate(todayDate)">
          回到今天
        </button>
        <input
          type="date"
          aria-label="选择日记日期"
          :value="selectedDate"
          :max="todayDate"
          :disabled="busy || confirmingDelete"
          @change="selectFromCalendar"
        />
      </div>
      <p v-if="historyError" role="alert">{{ historyError }}</p>
      <p v-else-if="historyLoading" class="muted" role="status">正在读取列表…</p>
      <p v-else-if="historyLoaded && !entries.length" class="muted">
        {{ activeQuery ? '没有找到包含该词的日记' : '还没有保存过日记' }}
      </p>
      <ul v-if="entries.length && !historyLoading && !historyError" class="history-list">
        <li v-for="entry in entries" :key="entry.date">
          <button
            type="button"
            class="history-entry"
            :class="{ selected: entry.date === selectedDate }"
            :aria-current="entry.date === selectedDate ? 'date' : undefined"
            :disabled="busy || confirmingDelete"
            @click="requestDate(entry.date)"
          >
            <time :datetime="entry.date">{{ entry.date }}</time>
            <span class="preview">{{ entry.preview }}</span>
          </button>
        </li>
      </ul>
      <div class="backup-menu">
        <button type="button" :aria-expanded="showBackup" @click="showBackup = !showBackup">
          备份与恢复
        </button>
      </div>
    </aside>

    <section class="editor">
      <div class="editor-bar">
        <span v-if="dirty" class="muted">有未保存修改</span>
        <span v-else-if="entryExists" class="muted" role="status">已保存</span>
        <button
          v-if="entryExists"
          type="button"
          class="delete"
          :disabled="busy || confirmingDelete || pendingDate !== null"
          @click="requestDelete"
        >
          删除日记
        </button>
        <button type="button" class="save" :disabled="!canSave" @click="save">
          {{ saving ? '正在保存…' : '保存' }}
        </button>
      </div>

      <h1>{{ heading }}</h1>

      <div v-if="closeRequested" class="notice" role="alert">
        <p v-if="busy">操作正在进行，请稍等片刻。</p>
        <p v-else-if="dirty">有未保存修改。要放弃修改并关闭窗口吗？</p>
        <p v-else>要关闭日记窗口吗？</p>
        <button type="button" @click="closeRequested = false">继续使用</button>
        <button type="button" :disabled="busy" @click="confirmClose">
          {{ dirty ? '放弃并关闭' : '确认关闭' }}
        </button>
      </div>
      <p v-if="closeError" role="alert">{{ closeError }}</p>

      <section v-if="showBackup" class="notice backup-panel" aria-label="备份与恢复">
        <p>导出包含全部已保存日记的明文 JSON。恢复只接受空库。</p>
        <p v-if="dirty" class="muted">请先保存当前编辑，再恢复备份。</p>
        <button type="button" :disabled="busy || closeRequested" @click="exportBackup">
          {{ backupMode === 'export' ? '正在导出…' : '导出备份' }}
        </button>
        <button type="button" :disabled="busy || dirty || closeRequested" @click="restoreBackup">
          {{ backupMode === 'restore' ? '正在恢复…' : '恢复备份' }}
        </button>
        <p v-if="backupMessage" role="status">{{ backupMessage }}</p>
        <p v-if="backupError" role="alert">{{ backupError }}</p>
      </section>
      <div v-if="confirmingDelete" class="notice" role="alert">
        <p>确认删除 {{ selectedDate }} 的日记？</p>
        <p v-if="dirty">未保存的修改也会清空。</p>
        <button type="button" :disabled="deleting" @click="confirmingDelete = false">取消</button>
        <button type="button" class="delete" :disabled="deleting" @click="deleteEntry">
          {{ deleting ? '正在删除…' : '确认删除' }}
        </button>
      </div>
      <div v-if="pendingDate" class="notice" role="alert">
        <p>有未保存修改。要放弃修改并打开 {{ pendingDate }} 吗？</p>
        <button type="button" @click="confirmDateChange">放弃并切换</button>
        <button type="button" @click="pendingDate = null">继续编辑</button>
      </div>
      <p v-if="loading" role="status">正在读取日记…</p>
      <p v-if="loadError" role="alert">{{ loadError }}</p>
      <p v-if="saveError" role="alert">{{ saveError }}</p>
      <p v-if="deleteError" role="alert">{{ deleteError }}</p>

      <textarea
        v-model="body"
        :disabled="!entryLoaded || busy || pendingDate !== null || confirmingDelete || closeRequested"
        aria-label="日记正文"
        placeholder="写下这一天的事…"
      ></textarea>
    </section>
  </main>
</template>

<style>
:root {
  color: #262821;
  background: #fcfaf5;
  font-family: "Microsoft YaHei", sans-serif;
}

body {
  margin: 0;
}

button,
input,
textarea {
  font: inherit;
  color: inherit;
}

button,
input {
  padding: 7px 9px;
  border: 1px solid #dedad0;
  border-radius: 6px;
  background: #fcfaf5;
}

button:not(:disabled) {
  cursor: pointer;
}

button:disabled {
  opacity: 0.55;
}

.diary {
  display: grid;
  grid-template-columns: 240px minmax(0, 1fr);
  min-height: 100vh;
}

.sidebar {
  display: flex;
  flex-direction: column;
  padding: 22px 16px;
  border-right: 1px solid #dedad0;
  background: #f4f0e7;
}

.sidebar h2 {
  margin: 0 0 16px;
}

.date-tools {
  display: grid;
  gap: 8px;
}

.history-search {
  margin-bottom: 10px;
}

.history-list {
  display: grid;
  gap: 4px;
  margin: 16px 0 0;
  padding: 0;
  list-style: none;
}

.history-entry {
  display: grid;
  gap: 4px;
  width: 100%;
  padding: 10px 11px;
  border-color: transparent;
  background: transparent;
  text-align: left;
}

.history-entry.selected,
.history-entry:not(:disabled):hover {
  background: #dbe3d6;
}

.preview {
  overflow: hidden;
  color: #555b52;
  font-size: 0.88rem;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.backup-menu {
  margin-top: auto;
  padding-top: 16px;
}

.backup-panel {
  margin-bottom: 16px;
}

.editor {
  padding: 24px 32px;
}

.editor-bar {
  display: flex;
  justify-content: flex-end;
  align-items: center;
  gap: 12px;
}

.save {
  padding-inline: 18px;
  border-color: #305748;
  background: #305748;
  color: white;
}

.delete {
  color: #8a362c;
}

.muted {
  color: #555b52;
  font-size: 0.88rem;
}

.notice {
  padding: 0 12px 12px;
  border: 1px solid #dedad0;
  border-radius: 6px;
  background: #f4f0e7;
}

.notice button + button {
  margin-left: 8px;
}

textarea {
  box-sizing: border-box;
  width: 100%;
  min-height: 280px;
  padding: 16px;
  border: 1px solid #dedad0;
  border-radius: 6px;
  background: transparent;
  line-height: 1.7;
  resize: vertical;
}
</style>
