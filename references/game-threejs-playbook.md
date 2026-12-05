# Three.js 默认栈落地手册（做游戏默认读）

> **什么时候读**：做游戏默认就用 Three.js 栈（浏览器：Vite + TypeScript + 原生 Three.js + 物理引擎 + 轻量 ECS；桌面/移动：Tauri 壳 + Three.js），所以写 3D 代码时读这份。**只有用户明确指定了其他技术栈才不读。**
> **定位**：`game-development.md` 是语言无关的原则，这份只给默认栈的**具体 API 与修复手法**，让 AI 不用猜"等价设置"是什么。用户指定其他技术栈 → 不读这份，按顶层原则自行落地。
> **注意**：这里是速查表，不是模板代码；按项目实际版本调整，别整段照抄。

## 一、视觉问题的具体修复（对应顶层十项清单）

| 现象 | Three.js 具体做法 |
|---|---|
| 颜色发白 / 过暗 | `renderer.outputColorSpace = SRGBColorSpace`；颜色贴图设 `texture.colorSpace = SRGBColorSpace`；法线 / 粗糙度这类数据贴图**不要**标 sRGB |
| 两个面在同一深度闪烁（z-fighting） | 共面几何用 `polygonOffset` 或把其中一面挪开一点；近裁面别设得远小于场景尺度 |
| 阴影痤疮 / 悬浮 / 静止闪烁 | 调 `shadow.bias`、`shadow.normalBias`；阴影相机范围别远大于场景；光源移走后阴影还在，检查是否需要更新阴影贴图 |
| 画布模糊 / 拉伸 / 内容跑出视口 | renderer 尺寸同步 canvas 的 CSS 尺寸；`setPixelRatio(Math.min(devicePixelRatio, 2))`；resize 后调 `camera.updateProjectionMatrix()` |
| 金属发黑 | `metalness` 高的材质必须设 `scene.environment`（环境贴图 / HDR） |
| 透明排序乱 / 光晕 | 大透明面设 `depthWrite: false`；必要时手动 `renderOrder` 或拆成小块 |
| 闪烁 / 爬行 / 细线抖动 | 开贴图 `anisotropy`；开抗锯齿；太细的几何加粗 |
| 缺面 / 露出背面 | 检查面朝向、材质 `side` 设置、几何法线 |
| 贴图缺失 / 拉伸 / 接缝 | 检查 UV、加载路径、重复模式与拉伸比例 |
| 主体出画 / 镜头穿模 | 相机跟随加平滑与碰撞回退；前景物体做遮挡淡出或剔除 |

## 二、帧循环性能陷阱（高严重度，每帧都跑）

- `requestAnimationFrame` 回调 / 帧更新钩子里**不要** `new Vector3()`、`new Color()`、新数组——提到模块级 scratch 对象，原地改。
- imperative 创建的 geometry / material / texture / renderTarget 必须在清理时 `dispose()`。
- 大量重复物体用 `InstancedMesh`，别一个个 mesh。
- 只在交互时才变的场景用按需渲染（`frameloop="demand"` + `invalidate()` 或等价机制），别一直全速渲染。
- 资源加载走引擎自带的 loader / 缓存，别自己裸 fetch 丢掉缓存与异步加载管理。
- canvas / window 上的事件监听、`ResizeObserver` 要有对应的清理。
- 射线检测用过滤后的目标列表，别每次 pointermove 对整个场景 raycast。
- 阴影 / 后期只给需要的局部开，别全局开。

## 三、把"文件所有权"落到 Three.js 项目

- 游戏规则（速度、伤害、换弹、胜负）集中在一个 rules 配置文件，场景和 UI 都读它，别在角色/敌人/UI 里各写一份。
- 每个 HUD 数据（血量 / 分数 / 计时）由一个 owner 模块产出，通过事件总线广播；界面层只订阅，不自己算。
- 引擎底层（渲染器 / 相机 / 输入 / 资源 / 事件总线）单独封装，业务模块只调用，不直接摸 renderer。
- 新增同类规则先找 owner 文件，别在别处临时加第二份；地图标记、出生点部署同理。

## 四、测试落地

- 核心规则（物理 / 伤害 / 同步）抽成不依赖 DOM / WebGL 的纯模块，用 Node 跑确定性测试（相同输入必得相同输出）。
- 浏览器里跑的交互测试单独放，不混进核心规则测试。
- 全量关卡 / 模型 / 长时间测试手动跑，不进每次默认检查。
- 测试通过不等于画面没问题——仍按顶层十项清单截图验收。

## 五、自检清单

- [ ] 视觉十项有截图证据，失败项按第一节修完用同视角复截
- [ ] 帧循环里没有每帧新建对象，GPU 资源有 `dispose()`
- [ ] 重复物体用了实例化，不需要持续刷新的场景用了按需渲染
- [ ] 核心规则能脱离浏览器跑确定性测试
- [ ] 规则 / HUD 数据各有单一 owner，没在别处加第二份
