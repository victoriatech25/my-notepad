# My-Notepad 진행 상황

> 새 대화를 시작할 때 가장 먼저 읽는 요약입니다. 판정·근거·체크리스트 원문은 [WORKPLAN.md](WORKPLAN.md)가 기준입니다.
> **마지막 갱신**: 2026-11-24 · **`v1.0.0` 공개** — G5 통과 · P6-J 완료 · **P6-K 새 창 🎨👤 Windows 통과·`main` 병합** · 다음: P6-K 🍎 macOS 확인

## 현재 상태

| Phase | 내용 | 상태 |
| :--- | :--- | :--- |
| Phase 0 | 기술 검증·UX 프로토타입·ADR | ✅ G0 통과 (2026-10-20) |
| Phase 1 | MVP 편집기·인코딩·파일 입출력·대용량 뷰어 | ✅ G1 통과 (2026-10-24) |
| Phase 2 | 에디터 고도화·스마트 하이라이트·사이드바 | ✅ G2 통과 (2026-10-24) |
| Phase 3 | Markdown 소스/미리보기/분할 | ✅ G3 통과 (2026-10-25) |
| Phase 4 | 찾기/바꾸기 | ✅ G4 통과 (2026-10-26) |
| Phase 5 | 배포·OS 통합 | ✅ G5 통과 (2026-10-31, `v1.0.0` 공개) |
| Phase 6 | 확장 기능 | **P6-A 문법 강조 ✅ 완료** (2026-10-27) · **P6-J 미리보기 글꼴 크기 연동 ✅ 완료** (2026-11-01) · **P6-K 새 창** 🎨👤 Windows 통과·`main` 병합 (2026-11-24) · 🍎 확인 대기 — 나머지 P6-B~I |

- G4: 🤖 macOS·CI 녹색(10MB 매치 카운트 최대 41.5ms, 검색 중 프레임 최대 8.82ms) · 🍎👤 macos-checklist §5 전 항목 통과 · G1-1 Windows 통과
- 🎨 UX 백로그 `필수`·`권장`·`보류` 0건 (UX-001~008 모두 재확인 완료, 2026-10-27 P5-UX에서 정리 — G5 조건 충족)

## 다음 할 일

- **결정 (2026-10-26)**: 서명 없는 배포 · 제품명 **Vic Notepad**(저장소·크레이트·실행 파일·설정 폴더 이름은 유지) · 앱 아이콘 D1안(하늘색 메모지 + 파란 연필) — PLAN.md v0.5
- **결정 (2026-10-27)**: 편집기 글꼴 설정은 글꼴·크기만 (`보기 → 글꼴…`) — PLAN.md v0.6 §2.4
- **결정 (2026-10-27)**: Phase 6 문법 강조는 `syntect` 대신 자체 경량 토크나이저 (WORKPLAN P6-A) — PLAN.md v0.7 §5 Phase 6
- **결정 (2026-11-01)**: `보기 → 글꼴…` 크기를 Markdown 미리보기 본문에도 적용 (배율 = 확대율 × 글꼴 크기 ÷ 13) — PLAN.md v0.8, WORKPLAN P6-J
- **결정 (2026-11-16)**: `파일 → 새 창`(`Ctrl+Shift+N` / `Cmd+Shift+N`) 추가 — 창마다 별도 프로세스, 탐색기에서 연 파일은 먼저 뜬 창으로 — PLAN.md v0.9, WORKPLAN P6-K
- **알려진 이슈**: KI-1 비트맵 글꼴(굴림체·Lucida Console 등)에서 영문·숫자에 문법 강조 색이 안 나옴 — 그대로 두기로, 2026-10-31 G5 알려진 이슈 목록으로 승인 (WORKPLAN G5 알려진 이슈 표)

1. **P6-K 새 창** 🍎 macOS 확인 (`cargo xtask try basic` + `.app` 설치본, macos-checklist §6)
2. Phase 6 P6-B~I (WORKPLAN §8)

## 사용자 대기 항목

| 항목 | 장비 | 상태 |
| :--- | :--- | :--- |
| G4 통합 시나리오 공통 항목 + Phase 4 🍎 확인 | MacBook | ✅ 2026-10-26 |
| G1-1 메모장 ANSI 한글 라운드트립 (Windows 전용) | Windows | ✅ 2026-10-26 |
| Phase 5 서명 인증서·개발자 계정 결정 | — | ✅ 2026-10-26 서명 없는 배포 |
| P5-01 아이콘·제품명 화면 확인 | MacBook | ✅ 2026-10-26 |
| P5-01 작업 표시줄 아이콘·실행 파일 속성 | Windows | ✅ 2026-10-26 |
| P5-02 설치·연결 프로그램·우클릭 메뉴·제거·포터블·SmartScreen | Windows | ✅ 2026-10-26 |
| P5-04 기존 창의 탭으로 열기·최소화 창 앞으로 | Windows | ✅ 2026-10-26 |
| P5-UX 🎨 도움말 창 3개 (단축키 목록·정규식 문법·정보) + 🎨👤 편집기 글꼴(보기 → 글꼴…) — `cargo xtask try help` | Windows | ✅ 2026-10-27 |
| 👤 탐색기 트리 이름이 편집기 글꼴·크기를 따름 + 🎨👤 P6-A 문법 강조 (WORKPLAN P6-A 🎨 2개·👤 3개) — `cargo xtask try syntax` | Windows | ✅ 2026-10-27 |
| 👤 P5-06 설치본 회귀 `v0.1.0-rc.3` — manual-test.md 50개 + 첫 화면 | Windows | ✅ 2026-10-27 |
| 🍎👤 P5-03 `.dmg` 설치·첫 실행 경고 넘기기·Finder 다음으로 열기(`.md`, 실행 중이면 같은 창 탭) — `cargo xtask package` (WORKPLAN P5-03 🍎 3개) | MacBook | ✅ 2026-10-27 |
| 🍎 P5-UX·P6-A macOS 확인 — `cargo xtask try help`·`cargo xtask try syntax` (macos-checklist §6) | MacBook | ✅ 2026-10-27 |
| 🍎👤 P5-06 macOS 설치본 회귀 `v0.1.0-rc.4` — manual-test.md 전체(macOS 대응표) | MacBook | ✅ 2026-10-28 |
| G5 알려진 이슈 목록 승인 (KI-1) | — | ✅ 2026-10-31 |
| G5 v1.0 릴리스 승인 (버전 1.0.0) | — | ✅ 2026-10-31 |
| `v1.0.0` 릴리스 공개 | — | ✅ 2026-10-31 |
| 👤 P6-J 미리보기 글꼴 크기 연동 (WORKPLAN P6-J 👤 3개) — `cargo xtask try markdown` | MacBook | ✅ 2026-11-01 |
| 🎨👤 P6-K 새 창 (WORKPLAN P6-K 🎨 2개·👤 3개) — `cargo xtask try basic` | Windows | ✅ 2026-11-24 |
| 🍎 P6-K 새 창 — `cargo xtask try basic` + `.app` 설치본 (macos-checklist §6) | MacBook | ⏳ 대기 |

## 최근 작업 기록

> 최신이 위. 대화를 마칠 때 한 줄씩 추가하고, 10줄이 넘으면 오래된 줄은 지운다 (상세는 git log·WORKPLAN §9).

- 2026-11-24 — P6-K: 🎨👤 Windows 확인 5개 항목 통과, `main` 병합 — 🍎 macOS 확인만 남음
- 2026-11-16 — P6-K: `파일 → 새 창`(`Ctrl+Shift+N`) 구현 (PLAN v0.9, `src/new_window.rs`), 🤖 통과 — 🎨👤 Windows 확인 요청
- 2026-11-01 — P6-J: 미리보기 본문이 `보기 → 글꼴…` 크기를 따르게 함 (PLAN v0.8), 👤 macOS 통과·`main` 병합 — **P6-J 완료**
- 2026-10-31 — **`v1.0.0` 공개** (릴리스 CI 녹색, 설치 파일 3개 체크섬 확인) — **G5 통과**
- 2026-10-31 — G5 v1.0 릴리스 승인 → 버전 `1.0.0`으로 올리고 `v1.0.0` 태그 push (초안 릴리스는 CI가 만든다)
- 2026-10-31 — G5 알려진 이슈 목록(KI-1) 사용자 승인
- 2026-10-28 — P5-06 macOS 회귀 통과(`v0.1.0-rc.4`, 설치·Gatekeeper는 CI 빌드로 다시 확인) — **P5-06 완료**, G5 승인만 남음
- 2026-10-27 — P5-05 마무리: 릴리스 파이프라인에 macOS Universal `.dmg`·체크섬, `v0.1.0-rc.4` 전부 녹색 — **P5-05 완료**
- 2026-10-27 — P5-03 🍎👤 통과(`.dmg` 설치·Gatekeeper·Finder 열기) + P5-UX·P6-A macOS 확인 통과, `main`에 병합 — **P5-03 완료**
- 2026-10-27 — P5-03 macOS 패키지 구현: Universal `.app`·ad-hoc 서명·`.dmg`(12.7MB), 문서 종류 연결, Finder 파일 열기(winit 수정 5) — 같은 창 탭 2개·Rosetta 기동 확인, 🍎👤 확인 요청
