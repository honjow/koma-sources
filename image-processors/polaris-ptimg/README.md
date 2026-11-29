# Polaris ptimg processor

只接受官网 ptimg v1 的单张 JPEG atlas 与 i: 坐标，逐行选择所有交错目标矩形，检查完整、不重叠的覆盖后，按生产 WriteOutput x=0、width=out_w、y=nextOutputRow 整行顺序输出。不得恢复成任意矩形写入；取消检查逐行保留。禁止访问账号、网络或编码字节，仅消费官网当前页给出的公开坐标。生产包最大 guest memory 128 pages。独立 Pillow 参考和严格宿主验证记录见 dist/wave-41/evidence。
