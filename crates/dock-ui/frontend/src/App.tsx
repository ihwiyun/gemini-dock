import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  ArrowUp,
  BookOpen,
  Bug,
  Check,
  Code2,
  Copy,
  FolderSearch,
  History,
  MessageSquarePlus,
  Minus,
  PanelRight,
  Plus,
  RotateCcw,
  Settings,
  ShieldAlert,
  Sparkles,
  Square,
  StopCircle,
  Terminal,
  Users,
  X,
} from "lucide-react";

interface ChatMessage {
  role: "system" | "user" | "assistant" | "tool";
  content: string;
}

interface WorkerSummary {
  id: number;
  title: string;
  status: string;
  messages: ChatMessage[];
  tool_logs: string[];
  last_diff_path?: string | null;
  last_diff?: string | null;
  pending_cmd?: string | null;
  pending_reason?: string | null;
  context_pct: number;
  compaction_count: number;
  compaction_banner?: string | null;
}

interface SkillDto {
  name: string;
  description: string;
}

interface SnapshotDto {
  gemini_cli_available: boolean;
  install_cmd: string;
  active_worker_index: number;
  workers: WorkerSummary[];
  skills: SkillDto[];
  change_history: string[];
  local_base_url: string;
  local_model: string;
}

interface LocalAttachment {
  name: string;
  isImage: boolean;
  previewUrl?: string;
}

const MODELS = [
  { label: "Gemini 2.5 Pro", id: "gemini-2.5-pro" },
  { label: "Gemini 2.5 Flash", id: "gemini-2.5-flash" },
  { label: "Gemini 2.0 Flash", id: "gemini-2.0-flash" },
  { label: "Local OpenAI API", id: "local" },
];

type RailView = "chat" | "swarm" | "skills" | "history" | "settings";
type InspectorTab = "diff" | "terminal";

export default function App() {
  const [snap, setSnap] = useState<SnapshotDto | null>(null);
  const [railView, setRailView] = useState<RailView>("chat");
  const [showInspector, setShowInspector] = useState(false);
  const [inspectorTab, setInspectorTab] = useState<InspectorTab>("diff");
  const [modelId, setModelId] = useState("gemini-2.5-pro");
  const [swarmMode, setSwarmMode] = useState(false);
  const [selectedSkill, setSelectedSkill] = useState<string | null>(null);
  const [input, setInput] = useState("");
  const [termCmd, setTermCmd] = useState("");
  const [attachments, setAttachments] = useState<LocalAttachment[]>([]);
  const [isDragging, setIsDragging] = useState(false);
  const [copiedIdx, setCopiedIdx] = useState<string | null>(null);
  const [toast, setToast] = useState<string | null>(null);
  const [localUrl, setLocalUrl] = useState("http://127.0.0.1:8080");
  const [localModel, setLocalModel] = useState("local-model");

  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const chatEndRef = useRef<HTMLDivElement | null>(null);

  const showToast = (msg: string) => {
    setToast(msg);
    setTimeout(() => setToast(null), 2600);
  };

  const refreshState = async () => {
    try {
      const s = await invoke<SnapshotDto>("get_app_state");
      setSnap(s);
      setLocalUrl(s.local_base_url);
      setLocalModel(s.local_model);
    } catch {
      setSnap({
        gemini_cli_available: true,
        install_cmd: "npm install -g @google/gemini-cli",
        active_worker_index: 0,
        workers: [
          {
            id: 0,
            title: "메인",
            status: "Idle",
            messages: [],
            tool_logs: [],
            context_pct: 0,
            compaction_count: 0,
          },
        ],
        skills: [],
        change_history: [],
        local_base_url: "http://127.0.0.1:8080",
        local_model: "local-model",
      });
    }
  };

  useEffect(() => {
    refreshState();
    let unlisten: (() => void) | undefined;
    listen("chat-event", () => {
      refreshState();
    })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const activeWorker = snap?.workers[snap.active_worker_index] ?? null;

  useEffect(() => {
    chatEndRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [activeWorker?.messages.length]);

  const handleFiles = (fileList: FileList | null) => {
    if (!fileList) return;
    const next: LocalAttachment[] = [];
    for (let i = 0; i < fileList.length; i++) {
      const f = fileList[i];
      const isImage = f.type.startsWith("image/");
      next.push({
        name: f.name,
        isImage,
        previewUrl: isImage ? URL.createObjectURL(f) : undefined,
      });
    }
    setAttachments((prev) => [...prev, ...next]);
  };

  const handleSend = async (overridePrompt?: string) => {
    const text = (overridePrompt ?? input).trim();
    if (!text && attachments.length === 0) return;

    if (text.startsWith("/run ")) {
      const cmd = text.slice(5).trim();
      setInput("");
      try {
        const s = await invoke<SnapshotDto>("run_shell_command", {
          command: cmd,
          approved: false,
        });
        setSnap(s);
        setShowInspector(true);
        setInspectorTab("terminal");
      } catch (e) {
        showToast(String(e));
      }
      return;
    }

    setInput("");
    const attNames = attachments.map((a) => a.name);
    setAttachments([]);

    try {
      const s = await invoke<SnapshotDto>("send_message", {
        payload: {
          prompt: text,
          model_id: modelId,
          swarm_mode: swarmMode,
          skill_name: selectedSkill,
          attachments: attNames,
        },
      });
      setSnap(s);
    } catch (e) {
      showToast(String(e));
    }
  };

  const win = (() => {
    try {
      return getCurrentWindow();
    } catch {
      return null;
    }
  })();

  const runningCount =
    snap?.workers.filter((w) => w.status === "Running").length ?? 0;
  const ctxPct = Math.min(100, Math.round(activeWorker?.context_pct ?? 0));

  return (
    <div
      className="flex flex-col h-screen w-screen bg-[#0B0E14] text-[#F0F4F8] border border-[#1F2633] overflow-hidden"
      onDragOver={(e) => {
        e.preventDefault();
        setIsDragging(true);
      }}
      onDragLeave={() => setIsDragging(false)}
      onDrop={(e) => {
        e.preventDefault();
        setIsDragging(false);
        handleFiles(e.dataTransfer.files);
      }}
    >
      {/* 1. Custom 38px Frameless Titlebar (#0B0E14, ZERO white Windows native bar) */}
      <header
        data-tauri-drag-region
        className="h-[38px] shrink-0 flex items-center justify-between px-3 bg-[#0B0E14] border-b border-[#1F2633]"
      >
        <div
          data-tauri-drag-region
          className="flex items-center gap-2.5 min-w-0"
        >
          <button
            onClick={() => setRailView("settings")}
            title={
              snap?.gemini_cli_available
                ? "Gemini CLI 연결됨"
                : "Gemini CLI 미설치 (클릭하여 설정)"
            }
            className="flex items-center gap-2 px-1.5 py-1 rounded-md hover:bg-[#161B26] transition-colors"
          >
            <span
              className={`w-2 h-2 rounded-full ${
                snap?.gemini_cli_available ? "bg-emerald-400" : "bg-amber-400"
              }`}
            />
            <span className="text-[12.5px] font-semibold tracking-tight text-[#F0F4F8]">
              gemini-dock
            </span>
          </button>

          <span className="text-[#2B3446] text-xs">/</span>

          {/* Compact Linear-style CTX 0% / 80% auto-compaction gauge */}
          <div
            className="flex items-center gap-2 px-2 py-0.5 rounded-md bg-[#111622] border border-[#1F2633]"
            title="컨텍스트 80% 도달 시 자동 압축 (TODO/plan 보존)"
          >
            <span className="text-[11px] font-mono text-[#8B95A5]">
              CTX {ctxPct}%
            </span>
            <div className="w-16 h-1.5 rounded-full bg-[#1F2633] overflow-hidden">
              <div
                className={`h-full rounded-full transition-all ${
                  ctxPct >= 80 ? "bg-amber-400" : "bg-[#3B82F6]"
                }`}
                style={{ width: `${Math.max(4, ctxPct)}%` }}
              />
            </div>
            <span className="text-[10px] font-mono text-[#647084]">80%</span>
          </div>
        </div>

        {/* Right titlebar controls */}
        <div className="flex items-center gap-1">
          <button
            onClick={() => setShowInspector((v) => !v)}
            title="우측 Diff · 터미널 패널 토글"
            className={`flex items-center gap-1.5 px-2 py-1 rounded-md text-[11.5px] transition-colors ${
              showInspector
                ? "bg-[#1A2640] text-[#60A5FA] border border-[#3B82F6]/40"
                : "text-[#8B95A5] hover:bg-[#161B26] hover:text-[#F0F4F8]"
            }`}
          >
            <PanelRight className="w-3.5 h-3.5" />
            <span>패널</span>
          </button>

          <div className="w-px h-3.5 bg-[#1F2633] mx-1" />

          <button
            onClick={() => win?.minimize()}
            title="최소화"
            className="w-7 h-7 flex items-center justify-center rounded-md text-[#8B95A5] hover:bg-[#161B26] hover:text-[#F0F4F8] transition-colors"
          >
            <Minus className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={() => win?.toggleMaximize()}
            title="최대화"
            className="w-7 h-7 flex items-center justify-center rounded-md text-[#8B95A5] hover:bg-[#161B26] hover:text-[#F0F4F8] transition-colors"
          >
            <Square className="w-3 h-3" />
          </button>
          <button
            onClick={() => win?.close()}
            title="닫기"
            className="w-7 h-7 flex items-center justify-center rounded-md text-[#8B95A5] hover:bg-red-500/20 hover:text-red-400 transition-colors"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      </header>

      {/* Main Body */}
      <div className="flex flex-1 min-h-0 overflow-hidden">
        {/* 2. Left 52px Slim Rail (#111622) */}
        <aside className="w-[52px] shrink-0 bg-[#111622] border-r border-[#1F2633] flex flex-col items-center py-2.5 justify-between">
          <div className="flex flex-col items-center gap-1.5">
            <RailButton
              active={false}
              title="새 채팅"
              onClick={async () => {
                setRailView("chat");
                try {
                  setSnap(await invoke<SnapshotDto>("new_chat"));
                } catch {}
              }}
            >
              <MessageSquarePlus className="w-[18px] h-[18px]" />
            </RailButton>

            <div className="relative">
              <RailButton
                active={railView === "swarm"}
                title={`4워커 스웜 (실행 중 ${runningCount}/4)`}
                onClick={() =>
                  setRailView((v) => (v === "swarm" ? "chat" : "swarm"))
                }
              >
                <Users className="w-[18px] h-[18px]" />
              </RailButton>
              {runningCount > 0 && (
                <span className="absolute -top-0.5 -right-0.5 w-4 h-4 rounded-full bg-[#3B82F6] text-[10px] font-bold flex items-center justify-center text-white">
                  {runningCount}
                </span>
              )}
            </div>

            <RailButton
              active={railView === "skills"}
              title="SKILL.md 로더"
              onClick={() =>
                setRailView((v) => (v === "skills" ? "chat" : "skills"))
              }
            >
              <BookOpen className="w-[18px] h-[18px]" />
            </RailButton>

            <RailButton
              active={railView === "history"}
              title="파일 변경 이력 · 1클릭 되돌리기"
              onClick={() =>
                setRailView((v) => (v === "history" ? "chat" : "history"))
              }
            >
              <History className="w-[18px] h-[18px]" />
            </RailButton>
          </div>

          <RailButton
            active={railView === "settings"}
            title="설정 (Gemini CLI · 로컬 API)"
            onClick={() =>
              setRailView((v) => (v === "settings" ? "chat" : "settings"))
            }
          >
            <Settings className="w-[18px] h-[18px]" />
          </RailButton>
        </aside>

        {/* 3. Center Workspace (#0B0E14) */}
        <main className="flex-1 flex flex-col min-w-0 bg-[#0B0E14] relative">
          {isDragging && (
            <div className="absolute inset-3 z-20 rounded-2xl border-2 border-dashed border-[#3B82F6] bg-[#0B0E14]/90 flex items-center justify-center pointer-events-none">
              <p className="text-sm font-medium text-[#60A5FA]">
                파일이나 이미지를 여기에 놓아 첨부하세요
              </p>
            </div>
          )}

          {/* Contextual Drawer for Swarm / Skills / History / Settings */}
          {railView !== "chat" && (
            <div className="px-6 pt-4">
              <div className="rounded-xl bg-[#111622] border border-[#1F2633] p-3.5 text-xs">
                {railView === "swarm" && (
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-semibold text-[#F0F4F8] mr-1">
                      4워커 스웜
                    </span>
                    {snap?.workers.map((w, idx) => (
                      <button
                        key={w.id}
                        onClick={async () =>
                          setSnap(
                            await invoke<SnapshotDto>("switch_worker", {
                              index: idx,
                            })
                          )
                        }
                        className={`px-2.5 py-1 rounded-lg border text-xs transition-colors ${
                          snap.active_worker_index === idx
                            ? "bg-[#1A2640] border-[#3B82F6] text-[#F0F4F8]"
                            : "bg-[#161B26] border-[#1F2633] text-[#8B95A5] hover:text-[#F0F4F8]"
                        }`}
                      >
                        {w.title} · {w.status}
                      </button>
                    ))}
                    {(snap?.workers.length ?? 0) < 4 && (
                      <button
                        onClick={async () =>
                          setSnap(await invoke<SnapshotDto>("add_worker"))
                        }
                        className="px-2.5 py-1 rounded-lg bg-[#161B26] border border-[#1F2633] text-[#8B95A5] hover:text-[#F0F4F8]"
                      >
                        + 워커 추가
                      </button>
                    )}
                  </div>
                )}

                {railView === "skills" && (
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-semibold text-[#F0F4F8] mr-1">
                      SKILL.md 로더
                    </span>
                    {snap?.skills.length ? (
                      snap.skills.map((sk) => {
                        const active = selectedSkill === sk.name;
                        return (
                          <button
                            key={sk.name}
                            title={sk.description}
                            onClick={() =>
                              setSelectedSkill(active ? null : sk.name)
                            }
                            className={`px-2.5 py-1 rounded-lg border transition-colors ${
                              active
                                ? "bg-[#1A2640] border-[#3B82F6] text-[#F0F4F8]"
                                : "bg-[#161B26] border-[#1F2633] text-[#8B95A5] hover:text-[#F0F4F8]"
                            }`}
                          >
                            /{sk.name}
                          </button>
                        );
                      })
                    ) : (
                      <span className="text-[#8B95A5]">
                        ~/.gemini/skills 또는 .agent/skills 에 SKILL.md 를 두면 자동 로드됩니다.
                      </span>
                    )}
                  </div>
                )}

                {railView === "history" && (
                  <div className="space-y-2">
                    <div className="flex items-center justify-between">
                      <span className="font-semibold text-[#F0F4F8]">
                        파일 변경 이력
                      </span>
                      <button
                        onClick={async () => {
                          try {
                            const msg = await invoke<string>("undo_last_change");
                            showToast(msg);
                          } catch (e) {
                            showToast(String(e));
                          }
                        }}
                        className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-[#161B26] border border-[#1F2633] text-[#F0F4F8] hover:bg-[#1E2534]"
                      >
                        <RotateCcw className="w-3.5 h-3.5" />
                        <span>마지막 변경 되돌리기</span>
                      </button>
                    </div>
                    {snap?.change_history.length ? (
                      <ul className="space-y-1 font-mono text-[11px] text-[#8B95A5]">
                        {snap.change_history.slice(-5).map((h, i) => (
                          <li key={i}>• {h}</li>
                        ))}
                      </ul>
                    ) : (
                      <p className="text-[#8B95A5]">아직 수정된 파일이 없습니다.</p>
                    )}
                  </div>
                )}

                {railView === "settings" && (
                  <div className="space-y-3">
                    <div className="flex flex-wrap items-center gap-2">
                      <span
                        className={
                          snap?.gemini_cli_available
                            ? "text-emerald-400 font-medium"
                            : "text-amber-400 font-medium"
                        }
                      >
                        {snap?.gemini_cli_available
                          ? "Gemini CLI 연결됨"
                          : "Gemini CLI 미설치:"}
                      </span>
                      {!snap?.gemini_cli_available && (
                        <>
                          <code className="px-2 py-0.5 rounded bg-[#0B0E14] text-[#8B95A5] font-mono">
                            {snap?.install_cmd}
                          </code>
                          <button
                            onClick={() => {
                              navigator.clipboard.writeText(
                                snap?.install_cmd ?? ""
                              );
                              showToast("설치 명령을 복사했습니다.");
                            }}
                            className="px-2 py-1 rounded-md bg-[#161B26] border border-[#1F2633] hover:bg-[#1E2534]"
                          >
                            복사
                          </button>
                          <button
                            onClick={async () =>
                              setSnap(
                                await invoke<SnapshotDto>("refresh_cli_status")
                              )
                            }
                            className="px-2 py-1 rounded-md bg-[#161B26] border border-[#1F2633] hover:bg-[#1E2534]"
                          >
                            재확인
                          </button>
                        </>
                      )}
                    </div>
                    <div className="flex items-center gap-2">
                      <input
                        value={localUrl}
                        onChange={(e) => setLocalUrl(e.target.value)}
                        placeholder="http://127.0.0.1:8080"
                        className="flex-1 px-2.5 py-1.5 rounded-lg bg-[#0B0E14] border border-[#1F2633] text-[#F0F4F8] outline-none focus:border-[#3B82F6]"
                      />
                      <input
                        value={localModel}
                        onChange={(e) => setLocalModel(e.target.value)}
                        placeholder="local-model"
                        className="w-36 px-2.5 py-1.5 rounded-lg bg-[#0B0E14] border border-[#1F2633] text-[#F0F4F8] outline-none focus:border-[#3B82F6]"
                      />
                      <button
                        onClick={async () => {
                          setSnap(
                            await invoke<SnapshotDto>("update_local_config", {
                              baseUrl: localUrl,
                              model: localModel,
                            })
                          );
                          showToast("로컬 API 설정을 저장했습니다.");
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#3B82F6] text-white font-medium hover:bg-blue-500"
                      >
                        저장
                      </button>
                    </div>
                  </div>
                )}
              </div>
            </div>
          )}

          {/* Chat Stream or Welcome Screen */}
          <div className="flex-1 overflow-y-auto px-6 py-5">
            {!activeWorker || activeWorker.messages.length === 0 ? (
              <div className="h-full flex flex-col items-center justify-center max-w-2xl mx-auto">
                <div className="w-10 h-10 rounded-xl bg-[#111622] border border-[#1F2633] flex items-center justify-center mb-4">
                  <Sparkles className="w-5 h-5 text-[#3B82F6]" />
                </div>
                <h1 className="text-2xl font-semibold tracking-tight text-[#F0F4F8]">
                  무엇을 도와드릴까요?
                </h1>
                <p className="text-[13px] text-[#8B95A5] mt-2">
                  파일·이미지를 끌어다 놓거나 아래 빠른 시작 카드로 바로 시작하세요
                </p>

                <div className="grid grid-cols-3 gap-3 w-full mt-8">
                  <QuickCard
                    icon={<Code2 className="w-4 h-4 text-[#3B82F6]" />}
                    title="코드 리뷰"
                    desc="변경된 파일의 버그·성능·보안 점검"
                    onClick={() =>
                      handleSend(
                        "현재 워크스페이스의 핵심 소스 코드를 리뷰하고 개선점을 정리해 줘."
                      )
                    }
                  />
                  <QuickCard
                    icon={<Bug className="w-4 h-4 text-[#3B82F6]" />}
                    title="버그 수정"
                    desc="오류 원인 추적 및 최소 패치 제안"
                    onClick={() =>
                      handleSend(
                        "에러 로그나 테스트 실패 원인을 분석하고 안전한 수정 패치를 제안해 줘."
                      )
                    }
                  />
                  <QuickCard
                    icon={<FolderSearch className="w-4 h-4 text-[#3B82F6]" />}
                    title="폴더 분석"
                    desc="프로젝트 구조·아키텍처 한눈에 파악"
                    onClick={() =>
                      handleSend(
                        "현재 프로젝트 폴더 구조와 핵심 모듈 역할을 간결하게 요약해 줘."
                      )
                    }
                  />
                </div>
              </div>
            ) : (
              <div className="max-w-3xl mx-auto space-y-4">
                {activeWorker.compaction_banner && (
                  <div className="px-3 py-2 rounded-lg bg-[#1A2640] border border-[#3B82F6]/30 text-xs text-[#93C5FD]">
                    {activeWorker.compaction_banner}
                  </div>
                )}

                {activeWorker.messages.map((m, idx) =>
                  m.role === "user" ? (
                    <div key={idx} className="flex justify-end">
                      <div className="max-w-[80%] rounded-2xl px-4 py-2.5 bg-[#161B26] border border-[#1F2633] text-[13.5px] leading-relaxed selectable whitespace-pre-wrap">
                        {m.content}
                      </div>
                    </div>
                  ) : (
                    <div
                      key={idx}
                      className="rounded-2xl p-4 bg-[#111622] border border-[#1F2633] space-y-2 selectable"
                    >
                      <div className="flex items-center justify-between">
                        <span className="flex items-center gap-1.5 text-xs font-medium text-[#60A5FA]">
                          <Sparkles className="w-3.5 h-3.5" /> Gemini
                        </span>
                        <button
                          onClick={() => {
                            navigator.clipboard.writeText(m.content);
                            setCopiedIdx(String(idx));
                            setTimeout(() => setCopiedIdx(null), 1500);
                          }}
                          className="text-[#8B95A5] hover:text-[#F0F4F8] p-1 rounded"
                        >
                          {copiedIdx === String(idx) ? (
                            <Check className="w-3.5 h-3.5 text-emerald-400" />
                          ) : (
                            <Copy className="w-3.5 h-3.5" />
                          )}
                        </button>
                      </div>
                      <div className="text-[13.5px] leading-relaxed text-[#F0F4F8] whitespace-pre-wrap">
                        {m.content}
                      </div>
                    </div>
                  )
                )}

                {activeWorker.pending_cmd && (
                  <div className="rounded-xl p-4 bg-[#1E1316] border border-red-500/40 space-y-2">
                    <div className="flex items-center gap-2 text-red-400 text-xs font-semibold">
                      <ShieldAlert className="w-4 h-4" />
                      <span>위험/비신뢰 명령 승인 필요</span>
                    </div>
                    <p className="text-xs text-[#8B95A5]">
                      {activeWorker.pending_reason}
                    </p>
                    <pre className="p-2.5 rounded-lg bg-[#0B0E14] font-mono text-xs text-[#F0F4F8] overflow-x-auto">
                      $ {activeWorker.pending_cmd}
                    </pre>
                    <div className="flex gap-2 pt-1">
                      <button
                        onClick={async () =>
                          setSnap(
                            await invoke<SnapshotDto>("run_shell_command", {
                              command: activeWorker.pending_cmd,
                              approved: true,
                            })
                          )
                        }
                        className="px-3 py-1.5 rounded-lg bg-emerald-600/20 border border-emerald-500/40 text-emerald-300 text-xs hover:bg-emerald-600/30"
                      >
                        허용
                      </button>
                      <button
                        onClick={async () =>
                          setSnap(
                            await invoke<SnapshotDto>("reject_pending_command")
                          )
                        }
                        className="px-3 py-1.5 rounded-lg bg-red-600/20 border border-red-500/40 text-red-300 text-xs hover:bg-red-600/30"
                      >
                        거부
                      </button>
                    </div>
                  </div>
                )}

                {activeWorker.status === "Running" && (
                  <button
                    onClick={async () =>
                      setSnap(await invoke<SnapshotDto>("stop_worker"))
                    }
                    className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-red-500/15 border border-red-500/40 text-red-400 text-xs hover:bg-red-500/25"
                  >
                    <StopCircle className="w-3.5 h-3.5" />
                    <span>중단 (Stop)</span>
                  </button>
                )}

                <div ref={chatEndRef} />
              </div>
            )}
          </div>

          {/* 4. Bottom Floating Composer (#161B26, border #1F2633) */}
          <div className="px-6 pb-5 pt-2 shrink-0">
            <div className="max-w-3xl mx-auto">
              {attachments.length > 0 && (
                <div className="flex flex-wrap gap-2 mb-2.5">
                  {attachments.map((att, idx) =>
                    att.isImage && att.previewUrl ? (
                      <div key={idx} className="relative group">
                        <img
                          src={att.previewUrl}
                          alt={att.name}
                          className="h-16 w-24 object-cover rounded-lg border border-[#1F2633]"
                        />
                        <button
                          onClick={() =>
                            setAttachments((prev) =>
                              prev.filter((_, i) => i !== idx)
                            )
                          }
                          className="absolute -top-1.5 -right-1.5 w-5 h-5 rounded-full bg-[#0B0E14] border border-[#1F2633] flex items-center justify-center text-[#8B95A5] hover:text-white opacity-0 group-hover:opacity-100 transition-opacity"
                        >
                          <X className="w-3 h-3" />
                        </button>
                      </div>
                    ) : (
                      <div
                        key={idx}
                        className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-[#161B26] border border-[#1F2633] text-xs text-[#F0F4F8]"
                      >
                        <span>{att.name}</span>
                        <button
                          onClick={() =>
                            setAttachments((prev) =>
                              prev.filter((_, i) => i !== idx)
                            )
                          }
                          className="text-[#8B95A5] hover:text-white"
                        >
                          <X className="w-3 h-3" />
                        </button>
                      </div>
                    )
                  )}
                </div>
              )}

              <div className="rounded-xl bg-[#161B26] border border-[#1F2633] focus-within:border-[#3B82F6]/60 transition-colors p-3">
                <textarea
                  rows={2}
                  value={input}
                  onChange={(e) => setInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" && (e.ctrlKey || !e.shiftKey)) {
                      e.preventDefault();
                      handleSend();
                    }
                  }}
                  placeholder="메시지를 입력하세요... (Enter 전송 · Shift+Enter 줄바꿈 · 파일 드래그 앤 드랍)"
                  className="w-full resize-none bg-transparent text-[13.5px] text-[#F0F4F8] placeholder-[#8B95A5] outline-none selectable"
                />

                <div className="flex items-center justify-between pt-2.5 mt-1 border-t border-[#1F2633]/60">
                  <div className="flex items-center gap-2">
                    <input
                      ref={fileInputRef}
                      type="file"
                      multiple
                      className="hidden"
                      onChange={(e) => handleFiles(e.target.files)}
                    />
                    <button
                      onClick={() => fileInputRef.current?.click()}
                      title="파일 · 이미지 첨부"
                      className="w-7 h-7 rounded-lg bg-[#1E2430] border border-[#262D3D] flex items-center justify-center text-[#F0F4F8] hover:bg-[#262E3D] transition-colors"
                    >
                      <Plus className="w-4 h-4" />
                    </button>

                    {/* Model Selector Chip */}
                    <select
                      value={modelId}
                      onChange={(e) => setModelId(e.target.value)}
                      className="h-7 px-2.5 rounded-lg bg-[#1E2430] border border-[#262D3D] text-xs text-[#F0F4F8] outline-none hover:bg-[#262E3D] cursor-pointer"
                    >
                      {MODELS.map((m) => (
                        <option
                          key={m.id}
                          value={m.id}
                          className="bg-[#111622] text-[#F0F4F8]"
                        >
                          {m.label}
                        </option>
                      ))}
                    </select>

                    {/* [단독 / 4워커 스웜] Segmented Switch */}
                    <div className="flex items-center p-0.5 rounded-lg bg-[#111622] border border-[#1F2633]">
                      <button
                        onClick={() => setSwarmMode(false)}
                        className={`px-2.5 py-0.5 rounded-md text-[11.5px] transition-colors ${
                          !swarmMode
                            ? "bg-[#1E2430] text-[#F0F4F8] font-medium"
                            : "text-[#8B95A5] hover:text-[#F0F4F8]"
                        }`}
                      >
                        단독
                      </button>
                      <button
                        onClick={() => setSwarmMode(true)}
                        className={`px-2.5 py-0.5 rounded-md text-[11.5px] transition-colors ${
                          swarmMode
                            ? "bg-[#1E2430] text-[#60A5FA] font-medium"
                            : "text-[#8B95A5] hover:text-[#F0F4F8]"
                        }`}
                      >
                        4워커 스웜
                      </button>
                    </div>
                  </div>

                  <button
                    onClick={() => handleSend()}
                    title="전송"
                    className="w-8 h-8 rounded-lg bg-[#3B82F6] hover:bg-blue-500 flex items-center justify-center text-white transition-colors"
                  >
                    <ArrowUp className="w-4 h-4" />
                  </button>
                </div>
              </div>

              {toast && (
                <div className="mt-2 text-xs text-[#8B95A5] text-center">
                  {toast}
                </div>
              )}
            </div>
          </div>
        </main>

        {/* 5. Collapsible Right Inspector (DEFAULT HIDDEN, #111622) */}
        {showInspector && (
          <aside className="w-[330px] shrink-0 bg-[#111622] border-l border-[#1F2633] flex flex-col p-3.5">
            <div className="flex items-center gap-1.5 mb-3">
              <button
                onClick={() => setInspectorTab("diff")}
                className={`px-2.5 py-1 rounded-lg text-xs transition-colors ${
                  inspectorTab === "diff"
                    ? "bg-[#1A2640] text-[#60A5FA] border border-[#3B82F6]/40"
                    : "bg-[#161B26] text-[#8B95A5] hover:text-[#F0F4F8]"
                }`}
              >
                Diff
              </button>
              <button
                onClick={() => setInspectorTab("terminal")}
                className={`flex items-center gap-1 px-2.5 py-1 rounded-lg text-xs transition-colors ${
                  inspectorTab === "terminal"
                    ? "bg-[#1A2640] text-[#60A5FA] border border-[#3B82F6]/40"
                    : "bg-[#161B26] text-[#8B95A5] hover:text-[#F0F4F8]"
                }`}
              >
                <Terminal className="w-3.5 h-3.5" />
                <span>터미널</span>
              </button>
            </div>

            {inspectorTab === "diff" ? (
              <div className="flex-1 overflow-auto text-xs">
                {activeWorker?.last_diff ? (
                  <div className="space-y-2">
                    <div className="flex items-center justify-between">
                      <span className="font-mono text-[#F0F4F8] truncate">
                        {activeWorker.last_diff_path}
                      </span>
                      <button
                        onClick={async () => {
                          try {
                            showToast(await invoke<string>("undo_last_change"));
                          } catch (e) {
                            showToast(String(e));
                          }
                        }}
                        className="px-2 py-1 rounded-md bg-[#161B26] border border-[#1F2633] text-[#F0F4F8] hover:bg-[#1E2430]"
                      >
                        되돌리기
                      </button>
                    </div>
                    <pre className="p-2.5 rounded-lg bg-[#0B0E14] font-mono text-[11px] leading-relaxed selectable">
                      {activeWorker.last_diff}
                    </pre>
                  </div>
                ) : (
                  <p className="text-[#8B95A5] mt-4">
                    파일 수정 시 Unified Diff와 1클릭 되돌리기가 표시됩니다.
                  </p>
                )}
              </div>
            ) : (
              <div className="flex-1 flex flex-col min-h-0 gap-2">
                <div className="flex gap-1.5">
                  <input
                    value={termCmd}
                    onChange={(e) => setTermCmd(e.target.value)}
                    onKeyDown={async (e) => {
                      if (e.key === "Enter" && termCmd.trim()) {
                        const c = termCmd.trim();
                        setTermCmd("");
                        setSnap(
                          await invoke<SnapshotDto>("run_shell_command", {
                            command: c,
                            approved: false,
                          })
                        );
                      }
                    }}
                    placeholder="샌드박스 명령 실행..."
                    className="flex-1 px-2.5 py-1.5 rounded-lg bg-[#0B0E14] border border-[#1F2633] text-xs text-[#F0F4F8] outline-none focus:border-[#3B82F6]"
                  />
                </div>
                <div className="flex-1 overflow-auto rounded-lg bg-[#0B0E14] border border-[#1F2633] p-2.5 font-mono text-[11px] text-[#8B95A5] space-y-2 selectable">
                  {activeWorker?.tool_logs.length ? (
                    activeWorker.tool_logs.map((l, i) => (
                      <pre key={i} className="whitespace-pre-wrap">
                        {l}
                      </pre>
                    ))
                  ) : (
                    <span>도구 및 터미널 실행 로그가 표시됩니다.</span>
                  )}
                </div>
              </div>
            )}
          </aside>
        )}
      </div>
    </div>
  );
}

function RailButton({
  active,
  title,
  onClick,
  children,
}: {
  active: boolean;
  title: string;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      onClick={onClick}
      title={title}
      className={`w-9 h-9 rounded-xl flex items-center justify-center transition-colors ${
        active
          ? "bg-[#1A2640] text-[#3B82F6] border border-[#3B82F6]/40"
          : "text-[#8B95A5] hover:bg-[#161B26] hover:text-[#F0F4F8]"
      }`}
    >
      {children}
    </button>
  );
}

function QuickCard({
  icon,
  title,
  desc,
  onClick,
}: {
  icon: React.ReactNode;
  title: string;
  desc: string;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      className="text-left rounded-xl p-4 bg-[#111622] border border-[#1F2633] hover:border-[#2E384D] hover:bg-[#161B26] transition-colors flex flex-col gap-2"
    >
      <div className="w-8 h-8 rounded-lg bg-[#161B26] border border-[#1F2633] flex items-center justify-center">
        {icon}
      </div>
      <div className="text-[13.5px] font-semibold text-[#F0F4F8]">{title}</div>
      <div className="text-[11.5px] leading-snug text-[#8B95A5]">{desc}</div>
    </button>
  );
}
