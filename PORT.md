# Upstream ports into the AMD release branch

What this branch has taken from upstream `larpcity/larp` `main`, and what it
looked at and left. `/port-main` reads this file: a commit listed here is not
offered again unless its row says when to look at it again.

Every upstream commit is named by its full 40-character SHA in the first
column of a table. Statuses:

- `ported`: on the branch whole, or with test-only changes listed in the notes.
- `partial`: on the branch in part; the notes say what is missing.
- `prerequisite`: not chosen, but brought in because a chosen commit needs it.
- `blocked`: left out because it needs upstream code the branch lacks, or
  clashes with the branch's own AMD changes. Offer it again once "Revisit when"
  is met.
- `not-applicable`: the fix does not apply to this branch. Do not offer it again
  unless "Revisit when" says otherwise.
- `skip`: left out on purpose (NVIDIA-only, Linux-only and the like).

Upstream often carries one change twice: as a pull request's own commit and as
the commit that landed on `main` (which then names the first in its own
`(cherry picked from commit ...)` line). A row covers both.

## Port of 2026-12-12 (branch `port-upstream-12122026`, from `64f3db99`)

Items 12-44 of that day's `/port-main` list: 60 upstream commits, 50 ported
(2 in part), 1 prerequisite, 10 left out. Build fixes on top: `d6eab17a`,
`5b6122d8`. A "yes" under Cache means the commit invalidates the shader or
pipeline cache: the next start translates and compiles everything again.

### Ported

| Upstream | Status | Branch | Cache | Subject | Notes |
|---|---|---|---|---|---|
| `ebdec9097b71ed287b2e8f1256f6449ddace7122` | ported | `c02f7db7` | yes | Bound fog tile worklists to the visible reconstruction grid |  |
| `1205bba80484faaed037e4627dd40ec51ed4fafc` | ported | `9d3fbe68` | yes | Check the maximum fog grid and both list offsets |  |
| `5abfcb0cc0d32b9e10d3b7e0a999194d9fdddccd` | ported | `784553a2` | yes | fix(shader): guard idle LDS reads in water culling |  |
| `0474854b080cdb495feb66b1d7be33dd6eaa88b3` | ported | `648b65b6` | yes | fix(shader): guard plane-shot idle LDS reads |  |
| `f93a07e9cc4e36fdbb3342331e2369060c70baa4` | ported | `b0a26810` |  | fix(gpu): retain depth twins and owned textures on HostList in host_barrier |  |
| `adeaab51ddad62aedc5e7986df6c4bee81237954` | ported | `0522f665` |  | fix(gpu/draw): build a table's list whole when the list before is short of records |  |
| `fe21e45c26159c16ba22befc151ea59c7ca0d318` | ported | `d0d8d03e` |  | fix(gpu/draw): build a table's list whole when the list before has words or places of another size |  |
| `a17f13845de97f387bb5d5b07111247640f14cbc` | ported | `84ec47f6` |  | fix(gpu/pipeline): a thread still on an older frame takes none of a newer frame's wait budget |  |
| `cc48a1b8d635ac8c09020fcee9ee4e5d41d90794` | ported | `48e883a3` |  | fix(gpu): validate typed buffer formats against host D3D12 support (#4179) |  |
| `608a6c7041c809c95def7c1855c4c551e9cbb135` | ported | `6e15d11f` |  | perf(gpu): stop pipeline workers compiling the same new shader twice (#4434) |  |
| `3fe1d518fb04ec29c7967679f766e3a02a74249d` | ported | `10eff516` |  | Clear retired staged descriptors before returning their slots to the heap (#5145) | tests: kept its own; dropped the sweep tests of unported e33e3692 |
| `15e1720e95ca163550e41e55a6b86c5597e2dc10` | ported | `b1570c4b` |  | fix(pipeline): sync cache writes and reject empty entries (#4355) |  |
| `4f8d396876a0df4f572e3a45027196039125e386` | ported | `a64300c5` | yes | perf(gpu): AMD root signatures (constants first + deny unused stages) (#5401) |  |
| `cdaa2a70332add3f05a44b8e6e2f5f093a271393` | ported | `2aac8d0b` |  | fix(gpu/shadow): a relay's reference takes only what reached title memory (#5122) | tests: kept its own; dropped the whole_due test of unported code |
| `86ae4598a6fa89c6fdaaf6e57de52c3a06e3ee73` | ported | `294090fa` |  | fix(gpu/rt): validate PERFORM_UPDATE compatibility and add intra-batch overlap UAV barriers (#5464) |  |
| `45a1509f818b848fd2083455912a2f9aad72a562` | ported | `6555374b` |  | fix(hle/dstorage): retain IDStorageFile references across queued reads (#5461) |  |
| `323edde0edda93788e7bf58947963b16280c6f45` | ported | `d1a1395f` |  | fix(gpu/wcheap): ignore read-lock unlocks so active write locks stay intact (#5466) |  |
| `db1f46be607956c4736802a3a7216e26c2ebc3bc` | ported | `7926470e` |  | fix(gpu/shadow): retire removed and replaced shadows outside BUFFERS.write() (#5470) |  |
| `7d8c67e127f798ae94b81d1e0c390442a1e5b83d` | ported | `76ece83c` |  | fix(gpu/rt): barrier destination AS and positions pool before rt::copied (#5484) |  |
| `e40a9ebf5d4b1bd30d12c358d4f830e19d94f6fd` | ported | `42cb0330` |  | fix(gpu/descriptor): keep backing ID3D12Resource alive inside Shifts (#5488) |  |
| `b0d219e6fe4ed0aefbbfc935cee14a72a42e796f` | ported | `ef624af0` |  | perf(gpu): commit streamed geometry buffers whole in VRAM on >=14 GiB GPUs (#5499) |  |
| `06f513b8902e18a6832159993d2de355f38c294f` | ported | `f00e9842` |  | fix(gpu/rt): order cross-queue RT writes against RT reads/writes in Touch::meet (#5507) | tests: kept the meet test; dropped upstream's own sparse-wait test |
| `e9ff69c1e94ce9c42f7ba9d024fb3f8c19b5d1a2` | ported | `d6c72cbc` |  | fix(gpu/descriptor): let typed buffer views reach 4 KiB past their last element (#5522) |  |
| `fcf0591eb1eff9712dc1060ef3aaf4a6b252288c` | ported | `5ff71bf3` |  | fix(gpu/streamed): synchronize WINDOWS updates and snapshots against torn reads (#5538) |  |
| `1af474ed1fb374d3e6dfa355781a98e1c7b25dd1` | ported | `4c777f91` |  | fix(gpu/shadow): register carded copies in CARDED before publishing entry.shadow (#5561) |  |
| `17ee07f48deb40eab0950a68005411cf69fdb409` | ported | `6bb675e1` |  | fix(gpu): clamp a twin copy's subresource range to the texture (#5563) (#5576) |  |
| `bbebd794c091a90a7bb5bf2cb284b93e1cb7bb17` | ported | `abd4b6f0` |  | fix(gpu/wcheap): balance open write locks on null-resource and post-leave unlocks (#5591) |  |
| `c7b642a4845b5c2a70fd748c4c45c8e1c52c44ad` | ported | `537e647a` |  | fix(gpu): bound wait_card with 1s device-removal checks and 60s timeout in release builds |  |
| `96a02bf93eb57ea0049b7f751657d25c7ba01640` | ported | `f462b6a2` |  | fix(gpu): keep waiting on live devices with periodic warnings instead of a 60s hard stop |  |
| `ce38c9cf4d54cbaae39c6d3b7a1d87b723ebf5cf` | ported | `c68f8bcf` |  | fix(gpu): handle WAIT_OBJECT_0, WAIT_TIMEOUT, and WAIT_FAILED distinctly in wait_card_bounded |  |
| `2544e5b0b8b07caafe1b5ca149493394118c1a67` | ported | `b6f647f8` |  | fix(gpu): bound synchronous submission wait in release builds and use host_if_initialized in wait polling |  |
| `c5f9a1d1ac5cf92566610a59701f26d0a8f6b5a1` | ported | `2a8672d1` |  | fix(gpu/rt): bounds-check meshlet decode indices and sanitize NaN/Inf vertices before BLAS builds (#2004) |  |
| `bb02a31e7fedd426f38f3fe71d1c0c92fb8c9b36` | prerequisite | `20dff1bc` |  | refactor(gpu): heaps' free-list bookkeeping as a device-free Free type (#4363) | the refactor f6c29944 needs (no behaviour change); upstream also has it as ef2136e5 |
| `f6c29944b2b4a8619133159f1f79818b8ac36972` | ported | `f1a96993` |  | fix(gpu): retry pooled heap growth after transient out-of-memory errors (#4620) | needed prerequisite bb02a31e (branch 20dff1bc) |
| `ca05609473664866d41dc93babfcc74ef5a70cbc` | partial | `9afdc6c5` | yes | fix(shader): readfirstlane with no lane in EXEC returned the upper half's lane 0 (#5912) | partial: the single-select fix only; the cached-ballot path and its tests are upstream code not on the branch |
| `a06698e2f21e19ee8da0e53b73104a71f8c28d03` | ported | `9207b762` |  | gpu: find a free dynamic descriptor run that lies across the search start (#5930) | dropped dynamic_refusal_due (unported d63d3e00) |
| `ee93df2d4dcd42df5baaa34c8d1deb0702b2d124` | ported | `592622fd` | yes | fix(shader/pairs): rewrite ballot extracts in conditional regions and wrap WAVE_READ_AT lane mod 64 (#5604) |  |
| `2447376c3800e553599b5b6ec4f2ad8c5fa2e3d9` | ported | `852e539e` |  | fix(gpu): bracket copy_into_block with COPY_SOURCE barrier (fixes black phone photos on AMD) (#2259) | tests: kept its own; dropped the tests of unported 9e856bac |
| `3bd694ac6c02faa6c41365a827ec89f997c7b80a` | ported | `32b61b22` |  | fix(gpu/barriers): split submit scopes at terminal texture accesses (#3330) | adapted: calls ExecuteCommandLists directly (no with_queue, which came with aborted 278c8452) |
| `5abd782affcd73fd3a9608a0d35613216b01b466` | ported | `646ea39a` | yes | fix(shader): refuse wave-wide widening around s_barrier in multi-wave groups (#5980) |  |
| `ebee99cfb5552708d46e71a3b6b58698cbfb5241` | ported | `5586c37c` | yes | fix(shader): s_add_i32, s_sub_i32 and s_addk_i32 set SCC to their signed overflow (#1837) | appended the test-only Module::listing helper |
| `94d17b14e66d43a8fc15415f72bb9ee829d32454` | ported | `2a4bec3b` | yes | fix(shader): guard idle LDS reads in the static sphere emitter (#5329) |  |
| `57fe799bb982ba6968a2414f3f0e44750fd72146` | ported | `b18a3240` | yes | fix(shader/opt): heap indices merge where neither kind is new to them |  |
| `d490b4bc532f4d2d7fec5521a8666a66d38494e0` | ported | `65abf02f` | yes | fix(gpu): retry refused replacement PSOs with cached translations (#6005) | the branch's Arc<[u8]> container type |
| `55f2ee00e62501d562dc5d97186e5579f75e5b6d` | ported | `6bf77a05` | yes | Assign partial host waves the final thread range in mixed-size groups (#3387) |  |
| `62785bee1afc51427de0c1e17843c63878558e73` | ported | `e3d09d4d` | yes | fix(shaders): count the local-shadow denoise records on the ballot taken before the branch (#3958) |  |
| `5a58cdce4cc0caf9c25b649778086c44e8be468c` | partial | `767e3ca1` | yes | fix(shader): preserve heap index kinds across FOLD (#6121) | partial: the code only; its test needs an upstream test kit not on the branch |
| `d09d7bbb7800c3fb07d2dc247153cc7d62c837b9` | ported | `8d725718` | yes | fix(shader/isa): fix RDNA2 bitwise abs/neg, v_cvt_rpi_i32_f32 double-rounding, v_interp_*_f16 modifiers, and image_get_lod slice read (#2095) | tests: kept its own; dropped dxil_ret_count. Needed Lower::src_bits (added in d6eab17a). A stray test of unported ddeceb8c was removed in 5b6122d8 |
| `013de34b61f67e226af5df9c17e8c7be302954c5` | ported | `7bf19c03` | yes | fix(gpu/blobs): guard GetCachedBlob pointers and slice lengths (#3518) | tests: kept its own; dropped the vkd3d test of an unported Wine commit. PR #376 test passes |
| `b6326a02c7b50753c6aadac8d33d157a94c67be3` | ported | `f18c251c` |  | fix(gpu/dlss): keep the render size within the 256 tiles the title's lighting lists (#6127) | test imports without the unported parse_preset |
| `2b581cc9c85a508a43ccb9dfa9870f22e5bc1831` | ported | `c6f41613` |  | fix(gpu/rt): keep updatable acceleration structures whole and order the RT copy (supersedes #4021) (#6204) |  |

### Left out

| Upstream | Status | Why | Revisit when |
|---|---|---|---|
| `fcd3dfe30a7f11f6700bfceb682f82789486462a` | blocked | needs the scoped cache digests (6a792ee3, c1a36163) | port 6a792ee3 and c1a36163 first |
| `f22954ef09af0ccdb682b8d3c1f026ada482e3f6` | blocked | builds on upstream's heap-pass frame gate (549b0dfc line) | port 549b0dfc first |
| `ebd92b72456e3836f571d029a889f62d91be0386` | blocked | its ready() wait rewrite conflicts with the branch's AMD skip-until-ready (f785d6fb) in pipeline/make.rs | needs a hand merge of the two wait policies |
| `5f05d69bf3b4daba0ca3efd5f6be43c50b062d97` | blocked | upstream restructured emit/lower.rs around it (2,000-line hunk) | needs the lower.rs restructuring |
| `c50948c19c7dd8262e37273620bd2e1d90e5f4aa` | blocked | entangled with upstream's mesh-lowering refactor of emit/lower.rs | needs the mesh-lowering refactor |
| `64dd250ec2de046087b3b90e6412fcd57b201529` | blocked | its partial-wave f16 sum is already on the branch (44b6a8dd); the other half needs the #432 lane-pair webs (2fb7dd36 and follow-ups) | port the #432 stack first |
| `278c8452a463e16efafe3c4f477d018fb8b560f7` | skip | NVIDIA driver crash fix (nvwgf2umx.dll); conflicts with the branch FG pacer and unported mips code |  |
| `da95d17e8d7a2123951b50578d3c1a86f93c1cc0` | not-applicable | fixes 549b0dfc, which is not on the branch | relist only if 549b0dfc is ported |
| `e5e389798f85667d0b92e07c3ca3835f8ca40921` | not-applicable | restores a VIEW_LIMIT clamp the branch never dropped |  |
| `f3a7cd5025278f9b2828a2911af687493d81e7ba` | not-applicable | only changes anything under Wine/DXVK; needs c64d77b3 |  |

### Follow-up candidates

Not chosen in this port, but worth a look in the next one:

- The #432 lane-pair webs (`2fb7dd361ce79b3435ecc588574a5b20a5040785` and its
  follow-ups): with them, `64dd250e` gets the last two compute programs
  translating on 64-lane hosts.
- `ddeceb8c38e9dfc7f1c6ef72dceb47b1b32aceeb`: wave32 `lane_uniform` fix; may
  matter for the branch's AMD wave32 retries.

## From iceboerg00/larp-amd (2026-12-13)

Not upstream: taken by hand from the fork's `main` at
`3b762b79` (amd-4.7.3), whose 4.7 is one squashed commit, so the first
column names the fork commit and the file the change was lifted from.

| Fork | Status | Branch | Cache | Subject | Notes |
|---|---|---|---|---|---|
| `5414ec2a` `larp-hle/src/modules/dstorage.rs` | ported | `a7638e26` |  | DirectStorage: at most 4 workers unless `LARP_DSTORAGE_WORKERS` asks |  |
| `5414ec2a` `larp-gpu/src/descriptor/host.rs`, `draw.rs` | ported | see `git log` |  | The pass over the heap's buffer views does not name the slots it makes for the next pass | left out the fork's `LARP_PASS_ECHO=1` switch back to the old way |

Candidates for later: the deferred list translation (`LARP_DEFER_LISTS`,
`LARP_THIN_PRIORITY`; take it from upstream larpcity/larp#3863 rather than
the fork), submit-ahead (#5706), heap/object direct (#5707, overlaps this
branch's #1931 direct feed), GPU detiling of BC mips (`detile_gpu.rs`).

## Earlier ports

Commits brought in before 2026-12-12, from the `(cherry picked from commit ...)`
lines on the branch.

| Upstream | Status | Branch | Date | Subject |
|---|---|---|---|---|
| `27295e1934c4f0b0e90f8994759700745c961a0c` | ported | `32c7a371` | 2026-12-06 | fix(descriptor): a null unordered buffer view is raw where its view is |
| `490c6a6115361edbc344e0566004e9245f02e641` | ported | `6ed61a69` | 2026-12-06 | descriptor: test that a view with no description gets a raw null |
| `eb62aa10fee4ee9e4ed33a752610550070b7afa3` | ported | `62ca7c6f` | 2026-12-06 | xmem: keep a stretch below 4 GiB for the title's 32-bit graphics heap (#385) |
| `93b2ae8fef9ae6c0103d05fd2ed7fd4a09f5d33b` | ported | `39f7a188` | 2026-12-06 | xmem: test the kept stretch's exact fit and the one that does not fit |
| `57331da775f4f7f4d839a4f6063dee3ef4cb4a8a` | ported | `a7b86188` | 2026-12-06 | submission: send each buffer object up once a submission, not once per list that used it |
| `acd5defc82c7dc6b59b6f2e40339078d68b547d6` | ported | `6f1b3f4b` | 2026-12-06 | Shadow: accelerate changed_runs diffing with runtime-detected AVX2 |
| `226ce5e727aeb522b3bff02843281d801a4ffa4b` | ported | `44218d21` | 2026-12-06 | shadow: say an error only for asks that read a taken buffer through a window |
| `d6abbaf266ae22a2913916abdc81f97063142480` | ported | `b5cc12af` | 2026-12-06 | shadow: check every ask through a reused window for a taken buffer |
| `254fdb52a179b822a95272e4420a9ff7cef3ca08` | ported | `1072b960` | 2026-12-06 | fix(gpu): collect DRED on non-submit failures |
| `23f1eb293c79aacf31506921661ec90676750d8d` | ported | `a582c510` | 2026-12-06 | shadow: typed views in the fed heap's first lines get a buffer on their grid |
| `1373763752707c08923f421975054db5861db47b` | ported | `0a931de4` | 2026-12-06 | perf(gpu): lock-free RangeSet for WC/coherent/committed heap queries and ANY_TAKEN cleanup |
| `3bc2350109249cff43d31e7630874355bff40af5` | ported | `9370d0d7` | 2026-12-06 | test(gpu): add concurrent RangeSet publish/overflow stress test |
| `97b196fddfb42f72b14de3138e2d74f4951f1844` | ported | `072ad729` | 2026-12-06 | perf(dstorage): reuse store read/write scratch buffers and fix error/recovery bugs |
| `21c509f929779e0842749a65284c82c62f5f697a` | ported | `61ad5b89` | 2026-12-06 | Reset stale DLSS history and discard abandoned frame-generation inputs |
| `c6e27d2146623a81a2bebb78601dc450a5fc22bb` | ported | `e09817cf` | 2026-12-06 | frame generation: say which nvngx_dlssg.dll is loaded and what to try |
| `e898e29080fdec290a4da88c6848466c91add4b9` | ported | `531e793b` | 2026-12-06 | perf(gpu): add opt-in LARP_REFLEX_SLEEP=0 gate for pre-tick Reflex sleep |
| `7feb80ee671ecdef0f582d135957bddef2b5416d` | ported | `1909217b` | 2026-12-06 | docs(env): document LARP_REFLEX_SLEEP and its latency vs overlap tradeoff |
| `6d3919be27cb679b7eeaec3c5c07e06eb49da122` | ported | `19aaf0c2` | 2026-12-06 | Add opt-in residency for warmed graphics pipelines (#915) |
| `1a4d2dc539d8ae7827475c7bffd53a356139443a` | ported | `d6fd4bfc` | 2026-12-07 | fix(rt): trace a light record's heap slot only when it shows a structure (RDNA 2 world-entry crash) |
| `69b17a98aa1e8440ab72e8d65291ba3940457671` | ported | `11db1ace` | 2026-12-07 | fix(shaders): read cascade scalar UINT SRV as integer |
| `f8141d299f2ac9a35764a784d65d2ff0cb324f57` | ported | `7e0a7f08` | 2026-12-07 | perf(rt): add RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES to translated RayQuery emissions |
| `1f9a1a649f98b6e4b3d3cbcc11a46a9d2338cb4a` | ported | `4e4e0051` | 2026-12-07 | shader: heap-picked buffer atomics are typed through 32-bit integer views |
| `e803d711aad86f11a96deec84e18d0dbfa32a6f6` | ported | `1903165d` | 2026-12-07 | fix(shader): preserve R32_UINT shadow classifier accesses |
| `912fec4e60f445ef6d259b7ef8976725a11d653e` | ported | `ca513786` | 2026-12-07 | test(shader): cover scalar UINT table UAV lowering |
| `ff47df1bb8bf73f08253f1cff3d5c3864156a9d7` | ported | `b7a19c6c` | 2026-12-07 | fix(shader): constrain classifier UINT lowering to its fixed table entry |
| `5c0e05ee690af1f5431ac3e7a15446a720b590bd` | ported | `eae4837e` | 2026-12-07 | fix(shader): use UINT tile views in both active raster classifiers |
| `0cf2a35fb573cf9fec587e3827f52be911403a97` | ported | `d51aa5a9` | 2026-12-08 | fix(gpu): wait for pending copies before sparse tile unmaps on AMD 1.2.4 |
| `5807999432e8636aa619180ee2defe1999cb8c0e` | ported | `287139af` | 2026-12-08 | perf(present): fast-path execute_own and skip redundant backbuffer barrier (#1448) |
| `5fda31e8e50a63da72f0828fafe9bb1646bfba4f` | ported | `d80358ab` | 2026-12-08 | test(gpu): wait for null-event fence waiters instead of a 2 s deadline (#2531) |
| `2156be0f411b39d2c17781c2708331424d52f038` | ported | `757c627e` | 2026-12-08 | test(gpu): wait for the blob writer instead of a 5 s deadline (#2532) |
| `7d92e8633f23851015d5bb102698ec1d22e0b702` | ported | `c939d16c` | 2026-12-08 | fix(gpu): drop a reallocated big block's entry before the inner realloc frees it (#2537) |
| `9f10b05d13ef5087498035d00c253812afdf7fd1` | ported | `7ef37bdc` | 2026-12-08 | test(gpu): skip the cross-device half when WARP is the hardware device (#2603) |
| `54bf91a70f6b550ae905125411ee8e2e38b347ef` | ported | `f8b3fc5c` | 2026-12-08 | perf(gpu): deduplicate redundant fixed-function state calls and avoid depth-bounds QI (#1557) |
| `d964563723d1cf918d080f8afd31179817e9037c` | ported | `4a23b34b` | 2026-12-08 | perf(gpu): skip submitting untouched empty command lists to ExecuteCommandLists (#1230) |
| `4541604a9aa32f54101c064ce861c33b7eae4ca8` | ported | `8bd24a7e` | 2026-12-08 | fix(gpu): persist pipeline blobs for headless adapters (#1453) |
| `6410ff7e92b16179f995fc42708895a9ccb3909f` | ported | `33251077` | 2026-12-08 | hle: log and crash-log a hook's lost return before aborting (#2470) (#2516) |
| `de9b7f49291f741218c389ee81f10ad75bd7f022` | ported | `c0cbb896` | 2026-12-08 | fix(gpu): refuse GPUs missing barycentrics or mesh shaders at startup (#2761) |
| `7c24b49b3ecb252393a9cce9dc21b18e5b36b869` | ported | `49df1a72` | 2026-12-08 | fix(hooks): wrap the range allocator's slot ensure in its own lock (#709) |
| `d165fd67c6bd3c5afce75e59f1d4b63d87fe5c92` | ported | `01165a16` | 2026-12-08 | fix(larp-gpu): fix ResourceDesc1 64-byte ABI and allocation_info2 stride (#1825) |
| `0aa3fc8ab3cffd76b054fc397b6c2c4c85a20c34` | ported | `06360748` | 2026-12-08 | fix(input): route presenter window messages and retarget Raw Input on capture (#2772) |
| `2b3d97a89589dcf484d04e8b932285d507eec208` | ported | `722a88d2` | 2026-12-08 | fix(config): trim and unquote LARP_CACHE_DIR/LARP_DATA_DIR/LARP_GAME_DIR (#2743) |
| `d3c32116cd0e5e9f6b7d66c57383c363766402a1` | ported | `c34628af` | 2026-12-08 | feat: report peak GPU memory in frame reports (#2679) |
| `344f390ea96ba1e57f99718e57cc9b6dfe2e48cb` | ported | `edae239f` | 2026-12-08 | Mask Windows and Proton profile paths in zip-logs text entries (#2576) |
| `4869b47564f9271f5a85c5ac80cf4bee22b39dbb` | ported | `a7f75e5b` | 2026-12-08 | fix(xma): stop next_frame scan on 0x7fff end sentinel (#2428) |
| `76fe0d358a525a0d89cf9d8dae0c7d733a1dbb56` | ported | `0d626ee3` | 2026-12-08 | fix(pe/implib): count oversized archive member instead of failing parse (#2325) |
| `f243a15a8f955f5ee025acf6683884f8bec4553b` | ported | `760aa5e4` | 2026-12-08 | fix(gpu): refuse rectangles draws whose scratch size overflows u64 (#2251) |
| `f91f97b32a0a7eb74447c964586f7a6574c84f67` | ported | `de712cdf` | 2026-12-08 | fix(gpu): guard probe's target shape before CopyTextureRegion (#2154) |
| `365b2487c9cb95b8ae49d216f0550e5b7ccb26cd` | ported | `38d0367e` | 2026-12-08 | fix(gpu): normalize invalid enhanced barrier scopes (#2389) |
| `86c355019210c24416a4a7ef660824095a685072` | ported | `babd3bdb` | 2026-12-08 | test(gpu): pin the pipeline hold priority default to below (supersedes #1109) (#2072) |
| `590f3e7db5360b96c8e0d07f8f6d08cd9ea3c698` | ported | `ded97ac8` | 2026-12-08 | fix(gpu/readbacks): fix seqlock ordering and stale-hash race in closing()/check() (#1774) |
| `5d6dee048622a1aca17cba2329b84d1accbc6fb3` | ported | `18401313` | 2026-12-08 | fix(input): map vehicle headlights to Xbox X (#2747) |
| `bf4bcefcaa892c4966ddc4e6b78c6f7585d8bb08` | ported | `f3cb749f` | 2026-12-08 | gpu: keep the warm manifest when Tracy settings change (#2667) |
| `371c2afc494554425a1ffbfdae38da6c24828836` | ported | `534b87e9` | 2026-12-08 | fix(larp): stop quiet title watchdog before image unload (#2248) |
| `c023d6e62ff92d5bb3fce3e5402cc67eb3e8332b` | ported | `6235e9cc` | 2026-12-08 | fix(pe): reject sections beyond SizeOfImage (#3180) |
| `4c169683d0beece62e50dea161f34630344b3a93` | ported | `0fc6d53f` | 2026-12-08 | fix(gpu): leave a buffer view the title made with no elements null without a warning (#2493) |
| `0e5d599f577a93f8d05b0182d0ec17ddfd77c249` | ported | `0288e9ef` | 2026-12-08 | fix(gpu): read a DRED page fault cut to 48 bits as its sign-extended address (#2484) |
| `7583859cd0d9243fef9755768d84e88d3b2bb919` | ported | `13e4c0df` | 2026-12-08 | fix(loader): guard replay TLS and snapshot slot count (#2274) |
| `fd0e1aacc9c9d51a583e1fc6406117824519f2a7` | ported | `836ddd43` | 2026-12-08 | fix(audio): diagnose SpatialInitFn COM failures and fall back to a working spatial endpoint (#3179) |
| `446ff86636759a7a821b21ab7c88bb9fd3ad1f88` | ported | `0e5a08e9` | 2026-12-08 | fix(zip-logs): redact the user's own profile folder by its exact path (#3202) |
| `d4ebcd8b8e80d9ad18b70c468de7841473781b60` | ported | `68fd16e0` | 2026-12-08 | test(dstorage): run the mip-buffer tests one at a time (#3216) |
| `9adc437fafd7c30a9ca7401fad47661eb5a17086` | ported | `dcb27845` | 2026-12-08 | fix(larp-gpu): saturate the input element running offset in elements() (#3245) |
| `4a9ded8fafb6ecc636f51a8ca88d1c27ea0b7ff9` | ported | `848f7344` | 2026-12-08 | fix(hle/media): reject UNC file: URLs in media::local (#2310) |
| `2a9b9f017b283faf792c57195cc338c90fec7288` | ported | `81953f16` | 2026-12-08 | fix(core/policy): resolve .. components in non-existing paths (#2317) |
| `e94d3ce225ec4f49c756bb160a4a725690b8263e` | ported | `dfb19930` | 2026-12-08 | fix(gpu/rt): scan all block records when sizing packed index buffers (#2282) |
| `43620b3f9fe44dc833cb0224ede17bd73ab01c82` | ported | `051fec31` | 2026-12-08 | fix(input): isolate flight-claimed triggers and IJKL from throttle and camera fallbacks (#3212) |
| `c5afd02d7601963fae1d01bc31e0920f953189d7` | ported | `d9c307ee` | 2026-12-08 | Descriptors: a sampler's record in a heap of views becomes a null view (supersedes #665) (#3196) |
| `6e1c82a249eb1ccbfc7827e426aa54cdb86d12d6` | ported | `f4796eaf` | 2026-12-08 | fix(gpu/queue): held queue waits and signals retain a reference to their fence (#3033) |
| `4d6b1c2a1733fc03ed28d3618eea4917d5c42fc9` | ported | `91df3c43` | 2026-12-08 | fix(loader): clamp LARP_STACKS schedule times so overflow cannot panic (#3250) |
| `3e6c00c0ac806d8a910014dff6cb6ad297faf969` | ported | `57ebd328` | 2026-12-08 | perf(gpu): deduplicate copyback sources without scratch Vec (#2226) |
| `fdb35be7c1f42c9f47eaa3ba692e26111404b129` | ported | `1597a314` | 2026-12-08 | perf(gpu): reuse buffer object range scratch (#2338) |
| `c99392f3c3fc8b8f2407fe78f4aff0e8a9071649` | ported | `48817ed0` | 2026-12-08 | gpu: warn when frame generation makes frames larger than the monitor (#2445) (#2480) |
| `355755b715e8dbbc3d5e6b3d678a7cc78b3b6ea2` | ported | `363c8c76` | 2026-12-08 | feat(audio): add CPU reverb bypass (#2023) |
| `58a733cbf70fd91081d3b5f7a0b47bc103972aff` | ported | `ae6e2793` | 2026-12-08 | feat(hle): hold the world LOD scale at what lod_scale asks (#1937) |
| `072fb473e13e9f83873fee911f7689654cf4702d` | ported | `8f73d201` | 2026-12-08 | fix(gpu): do not initialize host D3D12 device during shader replacement (#3238) (#3256) |
| `34434050af46fa9c28fff3c71d8eac69e832ecc5` | ported | `2f4bad29` | 2026-12-08 | fix(gpu): log the replacement folder taken, and the other sets that exist (#2918) (#3232) |
| `1cfbb4d7e598a9d048fa44682ae316611537e0ee` | ported | `dba2347c` | 2026-12-08 | fix(pipeline): treat concurrent publisher's cache file as a hit (#2219) |
| `95974ea7e1d8867c3a944a34c9b1ebf78adb32b6` | ported | `2328d765` | 2026-12-08 | Mods: leave the .asi beside ViceHook.dll to ViceHook (fixes error 126 / double load) (#2741) |
| `7e484178ec24da37b356003503a1a73b6405e6aa` | ported | `63e87f14` | 2026-12-08 | test(gpu/readbacks): wait for an uncontested Equal in the seqlock concurrency test (#3565) |
| `9b3d8db98e5dfaf9c646808f9e05158765c2f9dc` | ported | `2208e674` | 2026-12-08 | fix(shader): round a reciprocal that feeds a rounding correctly so SSR reflections stop resolving in 4x4 squares (#3251) |
| `a832093c05da0d8dd28c70ad0251b0569ab690c3` | ported | `b7f958de` | 2026-12-08 | diag(gpu): log placed-view table fill in release builds (#3901) |
| `447b9cb12d82df989f1f4181709ff635d5ddc605` | ported | `64f3db99` | 2026-12-08 | perf(dstorage): read archives about 4x faster by giving each worker a file handle of its own (#3951) |
