import { createInstance } from "i18next";
import { initReactI18next } from "react-i18next";

const en = {
  appName: "Kanban",
  todo: "Todo",
  assignees: "Assignees",
  navigation: "Navigation",
  navigationDescription: "Switch between Todo and assignees.",
  toggleSidebar: "Toggle sidebar",
  closeSidebar: "Close sidebar",
  profile: "Profile",
  theme: "Theme",
  system: "System",
  light: "Light",
  dark: "Dark",
  language: "Language",
  japanese: "Japanese",
  english: "English",
  actions: "Actions",
  cancel: "Cancel",
  save: "Save",
  saving: "Saving…",
  edit: "Edit",
  remove: "Delete",
  deleting: "Deleting…",
  retry: "Retry",
  loading: "Loading…",
  loadMore: "Load more",
  errors: {
    notFound: "This item no longer exists.",
    unavailable: "The database is busy. Try again in a moment.",
    unexpected: "The operation failed. Please try again.",
  },
  todoBoard: {
    board: "Board",
    archived: "Archive",
    add: "New todo",
    editTitle: "Edit todo",
    deleteTitle: "Delete todo",
    confirmDelete: "Delete “{{title}}”?",
    cardActions: "Actions for {{title}}",
    moveTo: "Move to",
    archive: "Archive todo",
    restore: "Restore to board",
    emptyColumn: "No todos",
    emptyArchive: "No archived todos",
    loadFailed: "Couldn’t load todos",
    status: { not_started: "Not started", in_progress: "In progress", done: "Done" },
    fields: {
      title: "Title",
      description: "Description",
      assignee_id: "Assignee",
      due_at: "Due",
      started_at: "Started",
      completed_at: "Completed",
    },
    unassigned: "Unassigned",
    clearAssignee: "Clear assignee",
    noMatches: "No matching assignees",
    chooseDate: "Choose date",
    clearDue: "Clear due date",
    timeFor: "{{field}} time",
    editTimeFor: "Edit time for {{field}}",
    validation: {
      titleBlank: "Enter a title.",
      titleLong: "Use 100 characters or fewer for the title.",
      titleCharacter: "Use a single line without control characters.",
      descriptionLong: "Use 2,000 characters or fewer for the description.",
      descriptionCharacter: "Only tabs and line breaks are allowed as control characters.",
      unknownAssignee:
        "This assignee is no longer available. Select another or leave it unassigned.",
      statusChanged: "The status has changed. Reopen the todo to edit its current dates.",
      placementChanged: "The drop target has changed. Choose a new position and try again.",
      archived: "Restore this todo from the archive to edit it.",
    },
  },
  assigneeManager: {
    add: "Add assignee",
    name: "Name",
    editPerson: "Edit {{name}}",
    deletePerson: "Delete {{name}}",
    editTitle: "Edit assignee",
    deleteTitle: "Delete assignee",
    confirmDelete: "Delete “{{name}}” from the assignee list?",
    confirmUnassign:
      "“{{name}}” has assigned todos. Unassign those todos and delete this assignee?",
    unassignAndDelete: "Unassign and delete",
    empty: "No assignees yet",
    emptyDescription: "Add someone here to assign them to a todo.",
    loadFailed: "Couldn’t load assignees",
    blank: "Enter a name.",
    tooLong: "Use 50 characters or fewer.",
    invalidCharacter: "Use a single line without control characters.",
    invalidName: "Enter a valid name.",
  },
};

const ja: typeof en = {
  appName: "カンバン",
  todo: "Todo",
  assignees: "担当者管理",
  navigation: "ナビゲーション",
  navigationDescription: "Todo と担当者管理を切り替えます。",
  toggleSidebar: "サイドバーを開閉",
  closeSidebar: "サイドバーを閉じる",
  profile: "プロフィール",
  theme: "テーマ",
  system: "システム",
  light: "ライト",
  dark: "ダーク",
  language: "言語",
  japanese: "日本語",
  english: "英語",
  actions: "操作",
  cancel: "キャンセル",
  save: "保存",
  saving: "保存中…",
  edit: "編集",
  remove: "削除",
  deleting: "削除中…",
  retry: "再試行",
  loading: "読み込み中…",
  loadMore: "さらに表示",
  errors: {
    notFound: "対象が見つかりませんでした。",
    unavailable: "データベースが使用中です。少し待ってから再試行してください。",
    unexpected: "処理に失敗しました。もう一度お試しください。",
  },
  todoBoard: {
    board: "ボード",
    archived: "アーカイブ",
    add: "Todo を作成",
    editTitle: "Todo を編集",
    deleteTitle: "Todo を削除",
    confirmDelete: "「{{title}}」を削除しますか？",
    cardActions: "「{{title}}」の操作",
    moveTo: "移動先",
    archive: "アーカイブする",
    restore: "ボードに戻す",
    emptyColumn: "Todo はありません",
    emptyArchive: "アーカイブした Todo はありません",
    loadFailed: "Todo を読み込めませんでした",
    status: { not_started: "未着手", in_progress: "進行中", done: "完了" },
    fields: {
      title: "タイトル",
      description: "説明",
      assignee_id: "担当者",
      due_at: "期限",
      started_at: "開始日時",
      completed_at: "完了日時",
    },
    unassigned: "未割り当て",
    clearAssignee: "担当者の割り当てを解除",
    noMatches: "該当する担当者がいません",
    chooseDate: "日付を選択",
    clearDue: "期限を解除",
    timeFor: "{{field}}の時刻",
    editTimeFor: "{{field}}の時刻を編集",
    validation: {
      titleBlank: "タイトルを入力してください。",
      titleLong: "タイトルは100文字以内で入力してください。",
      titleCharacter: "タイトルには改行や制御文字を使えません。",
      descriptionLong: "説明は2,000文字以内で入力してください。",
      descriptionCharacter: "説明に使える制御文字はタブと改行です。",
      unknownAssignee:
        "この担当者は選択できません。別の担当者を選ぶか、割り当てを解除してください。",
      statusChanged: "状態が変わりました。Todo を開き直して日時を確認してください。",
      placementChanged: "移動先のカードが変わりました。位置を選び直してください。",
      archived: "編集するには、アーカイブからボードに戻してください。",
    },
  },
  assigneeManager: {
    add: "担当者を追加",
    name: "名前",
    editPerson: "「{{name}}」を編集",
    deletePerson: "「{{name}}」を削除",
    editTitle: "担当者を編集",
    deleteTitle: "担当者を削除",
    confirmDelete: "担当者一覧から「{{name}}」を削除しますか？",
    confirmUnassign:
      "「{{name}}」が担当している TODO があります。これらの TODO を未割り当てにして、この担当者を削除しますか？",
    unassignAndDelete: "割り当てを解除して削除",
    empty: "担当者がまだ登録されていません",
    emptyDescription: "ここに登録した担当者を TODO に割り当てられます。",
    loadFailed: "担当者一覧を読み込めませんでした",
    blank: "名前を入力してください。",
    tooLong: "名前は50文字以内で入力してください。",
    invalidCharacter: "名前には改行や制御文字を使えません。",
    invalidName: "名前を確認してください。",
  },
};

const resources = { en: { translation: en }, ja: { translation: ja } };
type Language = keyof typeof resources;
const languageKey = "kanban.language";

declare module "i18next" {
  interface CustomTypeOptions {
    resources: typeof resources.en;
  }
}

function initialLanguage() {
  try {
    const saved = localStorage.getItem(languageKey);
    if (saved === "en" || saved === "ja") return saved;
  } catch {
    // The webview can disable persistent storage.
  }
  return navigator.language;
}

export const i18n = createInstance();
i18n.on("languageChanged", () => {
  document.documentElement.lang = i18n.resolvedLanguage ?? "en";
});

void i18n.use(initReactI18next).init({
  resources,
  lng: initialLanguage(),
  supportedLngs: Object.keys(resources),
  load: "languageOnly",
  fallbackLng: "en",
  initAsync: false,
  interpolation: { escapeValue: false },
});

export function setLanguage(language: Language) {
  void i18n.changeLanguage(language);
  try {
    localStorage.setItem(languageKey, language);
  } catch {
    // The selection still applies for this session.
  }
}
