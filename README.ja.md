# Y-Zipper for SolidCraft

**Y-Zipper Direct for SolidCraft** は、作者版3MFなしで直線レール3本と着脱式スライダーを生成します。論文とGrasshopper定義に基づき、波形の歯、球状の突起と受け穴、ガイド溝、回転ロックをSolidCraftのソリッドとして作ります。 [論文と図版](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html) · [Grasshopper定義の解析](docs/upstream-analysis.md)

![SolidCraftのプラグインメニューから、平置きレールと回転ロック付きスライダーを実際に生成する操作](examples/images/direct-workflow.gif)

## SolidCraftで直接生成する

1. GitHub Actionsの `main` の成功した実行で、成果物 `y-zipper-review` から `y-zipper-direct-0.5.0.zip` を取り出します。SolidCraft 0.58.0の［環境設定 → プラグイン］でZIPをインストールします。 [GitHub Actionsのビルド](https://github.com/SpesTechLLC/Y-Zipper_for_SolidCraft/actions/workflows/plugin.yml?query=branch%3Amain)
2. ［プラグイン］で **Generate straight rails** を実行します。既定値は各レール8歯、長さ63.58 mmです。**Layout** を `flat` にすると印刷用に平置きされ、`closed` にすると閉じた状態が見られます。
3. 新規デザインで **Generate locking slider** を実行します。収束部と分離部が印刷向きで並びます。**Running clearance** はガイドと回転ロックの隙間で、既定値は0.38 mmです。
4. **Print chamfer** で印刷向けの面取りを調整します。既定値は0.30 mm、設定範囲は0〜0.50 mm（0.01 mm刻み）です。0 mmで面取りを省略します。レールは歯のベッド側、スライダーはフランジ底面と収束部の入口に適用します。
5. 各デザインを `.sc` で保存し、印刷する場合は3MFに書き出します。

平置きではレールの連結帯が1層目からベッドに載ります。スライダーは収束部のロック溝を下面に開き、分離部のロックピンに傾斜を付けました。直線レールは8 mmピッチです。作者版との互換性と印刷後の嵌合は未確認です。 [A1でのスライス比較](docs/validation.md#v041-print-oriented-geometry-on-windows)

## 経路に沿って生成する（v0.5.0試作）

`scripts/build.ps1` で生成した `dist/y-zipper-direct-0.5.0.zip` では、［プラグイン → Y-Zipper Direct for SolidCraft → **Generate Y-Zipper sweep**］が使えます。

1. **Centerline** で `bend`（円弧）、`coil`（らせん）、`line`（直線）、`sketch` を選びます。`sketch` では、1つの平面スケッチにある接線でつながった直線・円弧を進む順に選びます。
2. **Cross-section twist** で中心線まわりのねじれ角を指定します。直線にねじれを与えると、中心線に沿って三角断面が回転します。
3. **Layout** の `closed` で閉じた状態を生成します。同じ設定で `flat` を選ぶと、各レールの長さを個別に計算して平置きします。**Validate Y-Zipper sweep** では歯の組数と平置き長さを生成前に確認できます。

曲線部の歯間隔は干渉を避けるために調整します。平置きのレール長は歯の配置点間の距離から求める近似です。スケッチを編集したら再生成します。曲線部のスライダー走行と実際に印刷したレールの剛性は確認待ちです。 [論文の運動プリミティブ](https://hcie.csail.mit.edu/research/y-zipper/y-zipper.html) · [ロードマップ](docs/roadmap.md)

## ビルドと試し刷り用データ

Rust 1.94.1（`wasm32-unknown-unknown`）、wasm-tools 1.264.0、PowerShell 7、Node.js、SolidCraft CLI 0.58.0で `pwsh -File scripts/build.ps1` を実行します。次のコマンドで、直線レール・スライダーと経路生成のサンプルを `dist/sweep-preview` に出力できます。

```powershell
node scripts/verify-mcp.mjs dist/y-zipper-direct-0.5.0.zip --direct dist/sweep-preview
```

## ライセンス

合同会社SpesTechが著作権を持つSolidCraft向けの実装とドキュメントは、MITライセンスで公開しています。上流のGrasshopper定義と画像4枚には上流のMIT表記が適用されます。[MITライセンス](LICENSE) · [ライセンスと出典](docs/license-notes.md)

[English](README.md)
