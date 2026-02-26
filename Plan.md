# 第一步

目标：创建《明日方舟》(Arknights)和《明日方舟：终末地》(Arknights: Endfield)的抽卡记录导出程序

阅读从浏览器导出的网络记录：Arknights.json、Endfield-char.json、Endfield-weapon.json

将其写入文档`API.md`，以便后续编写导出程序时参考，一些敏感信息如token可用占位符代替，由于后续编写导出程序时将只依靠这个文档进行开发，所以请尽可能详细地记录下来

# 第二步

目标：创建《明日方舟》(Arknights)和《明日方舟：终末地》(Arknights: Endfield)的抽卡记录导出程序

Rust语言编写的命令行程序

由于官方API只提供近一段时间（约为90天）的抽卡记录，因此需要在本地缓存已获取的抽卡记录，每次运行通过增量更新的方式，以实现完整保存，一定要注意避免重复记录或遗漏记录！

UX：
- 开始运行程序
- 提示用户选择游戏（明日方舟/明日方舟：终末地）
- 提示用户选择导出方式（增量/全量）增量指只获取自上次导出后的新记录，全量指重新获取全部记录
- 提示用户输入<ACCOUNT_TOKEN>
- 根据选择的游戏调用相应的接口获取抽卡记录
- 将抽卡记录存储为json文件

可供参考的接口文档：
API.md、Arknights.json、Endfield-char.json、Endfield-weapon.json

具体实现计划请参考`DetailPlan.md`