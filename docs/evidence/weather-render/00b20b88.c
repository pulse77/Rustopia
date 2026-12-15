/* Background_StPatricks::Update() */

void __thiscall Background_StPatricks::Update(Background_StPatricks *this)

{
  long lVar1;
  long lVar2;
  int iVar3;
  ulong uVar4;
  long lVar5;
  float fVar6;
  float fVar7;

  lVar1 = *(long *)(this + 0x228);
  lVar2 = *(long *)(this + 0x220);
  if (lVar1 != lVar2) {
    uVar4 = 0;
    do {
      iVar3 = (int)uVar4;
      lVar5 = *(long *)(lVar2 + (long)iVar3 * 0x428);
      if ((((lVar5 == *(long *)(this + 0xb8)) || (lVar5 == *(long *)(this + 0xc0))) ||
          (lVar5 == *(long *)(this + 200))) ||
         (((lVar5 == *(long *)(this + 0xd0) || (lVar5 == *(long *)(this + 0xd8))) ||
          (lVar5 == *(long *)(this + 0xe0))))) {
        lVar2 = lVar2 + (long)iVar3 * 0x428;
        fVar7 = *(float *)(lVar2 + 0xb8);
        fVar6 = (float)SinGamePulseByMS((int)*(float *)(lVar2 + 0xbc));
                    /* catch() { ... } // from try @ 00b1fe3c with catch @ 00b20c38
                       catch() { ... } // from try @ 00b1fe8c with catch @ 00b20c38
                       catch() { ... } // from try @ 00b1ff50 with catch @ 00b20c38
                       catch() { ... } // from try @ 00b1ffc4 with catch @ 00b20c38 */
        *(float *)(lVar2 + 0xb0) = fVar7 * fVar6;
        *(undefined4 *)(lVar2 + 0xb4) = 0;
                    /* catch() { ... } // from try @ 00b1fd34 with catch @ 00b20c40 */
        *(undefined4 *)(lVar2 + 0x310) = 0x3f800000;
        lVar1 = *(long *)(this + 0x228);
        lVar2 = *(long *)(this + 0x220);
      }
      uVar4 = (ulong)(iVar3 + 1);
    } while (uVar4 < (ulong)((lVar1 - lVar2 >> 3) * 0x133f84cfe133f84d));
  }
  lVar1 = *(long *)(this + 0x250);
  if (*(long *)(this + 600) != lVar1) {
                    /* catch() { ... } // from try @ 00b1fd78 with catch @ 00b20c80 */
    uVar4 = 0;
    do {
      lVar1 = lVar1 + (long)(int)uVar4 * 0x428;
      fVar7 = *(float *)(lVar1 + 0xb8);
      fVar6 = (float)SinGamePulseByMS((int)*(float *)(lVar1 + 0xbc));
      *(float *)(lVar1 + 0xb0) = fVar7 * fVar6;
      *(undefined4 *)(lVar1 + 0xb4) = 0;
      *(undefined4 *)(lVar1 + 0x310) = 0x3f800000;
      lVar1 = *(long *)(this + 0x250);
                    /* catch() { ... } // from try @ 00b1fe0c with catch @ 00b20cbc */
      uVar4 = (ulong)((int)uVar4 + 1);
                    /* catch() { ... } // from try @ 00b1ffe0 with catch @ 00b20cc4
                       catch() { ... } // from try @ 00b20214 with catch @ 00b20cc4 */
                    /* catch() { ... } // from try @ 00b201dc with catch @ 00b20cc8 */
    } while (uVar4 < (ulong)((*(long *)(this + 600) - lVar1 >> 3) * 0x133f84cfe133f84d));
  }
  Background_Customizable::Update((Background_Customizable *)this);
  return;
}
