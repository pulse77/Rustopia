/* Background_Heart::Update() */

void __thiscall Background_Heart::Update(Background_Heart *this)

{
  long lVar1;
  long lVar2;
  long lVar3;
  float fVar4;
  float fVar5;

  lVar2 = 0;
  lVar3 = 0x40;
  do {
    lVar1 = *(long *)(this + 0x238) + lVar2;
    fVar5 = *(float *)(lVar1 + 0xb8);
    fVar4 = (float)SinGamePulseByMS((int)*(float *)(lVar1 + 0xbc));
    lVar2 = lVar2 + 0x428;
    lVar3 = lVar3 + -1;
    *(undefined4 *)(lVar1 + 0xb4) = 0;
    *(undefined4 *)(lVar1 + 0x310) = 0x3f800000;
    *(float *)(lVar1 + 0xb0) = fVar5 * fVar4;
  } while (lVar3 != 0);
                    /* try { // try from 00c05538 to 00d0557f has its CatchHandler @ 00c05538
                       catch() { ... } // from try @ 00c05538 with catch @ 00c05538
                       catch() { ... } // from try @ 00c0578c with catch @ 00c05538 */
  Background_Customizable::Update((Background_Customizable *)this);
  return;
}
