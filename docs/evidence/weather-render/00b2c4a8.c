/* Background_Haze::Update() */

void __thiscall Background_Haze::Update(Background_Haze *this)

{
  uint uVar1;
  long lVar2;
  long lVar3;
  Haze *this_00;
  uint uVar4;
  ulong uVar5;
  int iVar6;

                    /* catch() { ... } // from try @ 00b2bf28 with catch @ 00b2c4a8 */
  lVar2 = GetApp();
  uVar4 = (uint)(*(float *)(lVar2 + 0x1108) * 20.0);
  uVar1 = 0x14;
  if (uVar4 < 0x15) {
    uVar1 = uVar4;
  }
  *(uint *)(this + 0x118) = uVar1;
  lVar3 = GetApp();
  lVar2 = *(long *)(this + 0x1e0);
  if (*(long *)(this + 0x1e8) != lVar2) {
    iVar6 = *(int *)(lVar3 + 0x308);
    uVar5 = 0;
    do {
      this_00 = (Haze *)(lVar2 + uVar5 * 0x38);
      this_00[0x2a] = (Haze)((uint)uVar5 <= *(uint *)(this + 0x118));
      Haze::Update(this_00,(float)iVar6 / 1000.0);
      lVar2 = *(long *)(this + 0x1e0);
                    /* catch() { ... } // from try @ 00b2c420 with catch @ 00b2c544 */
      uVar5 = (ulong)((uint)uVar5 + 1);
                    /* try { // try from 00b2c548 to 00c2c57f has its CatchHandler @ 00b2c548
                       catch() { ... } // from try @ 00b2c548 with catch @ 00b2c548
                       catch() { ... } // from try @ 00b2c5a4 with catch @ 00b2c548
                       catch() { ... } // from try @ 00b2c628 with catch @ 00b2c548
                       catch() { ... } // from try @ 00b2c678 with catch @ 00b2c548
                       catch() { ... } // from try @ 00b2c87c with catch @ 00b2c548
                       catch() { ... } // from try @ 00b2cc34 with catch @ 00b2c548 */
    } while (uVar5 < (ulong)((*(long *)(this + 0x1e8) - lVar2 >> 3) * 0x6db6db6db6db6db7));
  }
  return;
}
