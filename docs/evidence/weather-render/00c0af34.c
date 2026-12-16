/* WARNING: Removing unreachable block (ram,0x00c0b084) */
/* Background_FloatingIslands::Update() */

void __thiscall Background_FloatingIslands::Update(Background_FloatingIslands *this)

{
  long lVar1;
  uint uVar2;
  ulong uVar3;
  float fVar4;
  float fVar5;
  float local_88;
  float local_80;

                    /* try { // try from 00c0af58 to 00d0af7f has its CatchHandler @ 00c0b2cc */
  Background_Customizable::Update((Background_Customizable *)this);
  GetScreenRect();
                    /* try { // try from 00c0af80 to 00d0af93 has its CatchHandler @ 00c0b3ac */
                    /* try { // try from 00c0af94 to 00d0afa3 has its CatchHandler @ 00c0b3b4 */
  if (1 < (ulong)((*(long *)(this + 0x228) - *(long *)(this + 0x220) >> 3) * 0x133f84cfe133f84d)) {
                    /* try { // try from 00c0afa4 to 00d0afb3 has its CatchHandler @ 00c0b3bc */
                    /* try { // try from 00c0afd4 to 00d0affb has its CatchHandler @ 00c0b2cc */
    uVar2 = 0;
    uVar3 = 1;
    do {
      lVar1 = GetBaseApp();
                    /* try { // try from 00c0affc to 00d0b00f has its CatchHandler @ 00c0b404 */
      fVar4 = *(float *)(*(long *)(this + 0x270) + (ulong)uVar2 * 4) +
              (float)*(int *)(lVar1 + 0x308) / 1000.0;
                    /* try { // try from 00c0b010 to 00d0b01f has its CatchHandler @ 00c0b40c */
      fVar5 = fVar4 + -6.2831855;
      if (fVar4 <= 6.2831855) {
        fVar5 = fVar4;
      }
      *(float *)(*(long *)(this + 0x270) + (ulong)uVar2 * 4) = fVar5;
      fVar5 = sinf(fVar5);
                    /* try { // try from 00c0b020 to 00d0b02f has its CatchHandler @ 00c0b414 */
      lVar1 = *(long *)(this + 0x220);
      *(float *)(lVar1 + uVar3 * 0x428 + 0x20) = (local_80 - local_88) * 0.0009765625 * fVar5 * 0.2;
      uVar3 = (ulong)(uVar2 + 2);
      uVar2 = uVar2 + 1;
                    /* try { // try from 00c0b050 to 00d0b05f has its CatchHandler @ 00c0b2cc */
    } while (uVar3 < (ulong)((*(long *)(this + 0x228) - lVar1 >> 3) * 0x133f84cfe133f84d));
  }
                    /* try { // try from 00c0b060 to 00d0b5b3 has its CatchHandler @ 00c0ae18 */
  return;
}
