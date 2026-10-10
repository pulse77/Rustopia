/* CRandom::Random(unsigned int) */

int __thiscall CRandom::Random(CRandom *this,uint param_1)

{
  long lVar1;
  ulong uVar2;
  int iVar3;
  long lVar4;
  ulong uVar5;
  
  if (param_1 != 0) {
    iVar3 = *(int *)(this + 5000);
    if (0x26f < iVar3) {
      if (iVar3 == 0x271) {
        *(undefined8 *)(this + 8) = 0x1105;
        *(undefined8 *)(this + 0x10) = 0x11efe201;
        uVar2 = 2;
        iVar3 = 3;
        *(undefined4 *)(this + 5000) = 2;
        *(undefined8 *)(this + 0x18) = 0x6d9307cd;
        *(undefined4 *)(this + 5000) = 3;
        do {
          *(ulong *)(this + (long)iVar3 * 8 + 8) =
               (ulong)(uint)(*(int *)(this + (-(uVar2 >> 0x1f) & 0xfffffff800000000 | uVar2 << 3) +
                                             8) * 0x10dcd);
          uVar2 = (ulong)*(uint *)(this + 5000);
          iVar3 = *(uint *)(this + 5000) + 1;
          *(int *)(this + 5000) = iVar3;
        } while (iVar3 < 0x270);
        *(undefined4 *)this = 0x1105;
      }
      uVar2 = *(ulong *)(this + 8);
      lVar4 = 0;
      do {
        uVar5 = uVar2 & 0x80000000;
        uVar2 = *(ulong *)(this + lVar4 + 0x10);
        lVar1 = lVar4 + 8;
        *(ulong *)(this + lVar4 + 8) =
             *(ulong *)(&DAT_01115cd0 + (uVar2 & 1) * 8) ^ *(ulong *)(this + lVar4 + 0xc70) ^
             (uVar2 & 0x7ffffffe | uVar5) >> 1;
        lVar4 = lVar1;
      } while (lVar1 != 0x718);
      uVar2 = *(ulong *)(this + 0x720);
      lVar4 = 0;
      do {
        uVar5 = uVar2 & 0x80000000;
        uVar2 = *(ulong *)(this + lVar4 + 0x728);
        lVar1 = lVar4 + 8;
        *(ulong *)(this + lVar4 + 0x720) =
             *(ulong *)(&DAT_01115cd0 + (uVar2 & 1) * 8) ^ *(ulong *)(this + lVar4 + 8) ^
             (uVar2 & 0x7ffffffe | uVar5) >> 1;
        lVar4 = lVar1;
      } while ((int)lVar1 != 0xc60);
      iVar3 = 0;
      *(ulong *)(this + 0x1380) =
           *(ulong *)(&DAT_01115cd0 + (*(ulong *)(this + 8) & 1) * 8) ^ *(ulong *)(this + 0xc68) ^
           (*(ulong *)(this + 8) & 0x7ffffffe | *(ulong *)(this + 0x1380) & 0x80000000) >> 1;
      *(undefined4 *)(this + 5000) = 0;
    }
    *(int *)(this + 5000) = iVar3 + 1;
    uVar2 = *(ulong *)(this + (long)iVar3 * 8 + 8) ^ *(ulong *)(this + (long)iVar3 * 8 + 8) >> 0xb;
    uVar2 = (uVar2 & 0x13a58ad) << 7 ^ uVar2;
    uVar2 = (uVar2 & 0x1df8c) << 0xf ^ uVar2;
    uVar2 = uVar2 ^ uVar2 >> 0x12;
    iVar3 = 0;
    if ((ulong)param_1 != 0) {
      iVar3 = (int)(uVar2 / param_1);
    }
    return (int)uVar2 - iVar3 * param_1;
  }
  return 0;
}
