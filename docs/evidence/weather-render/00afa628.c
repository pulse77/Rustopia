
/* Background_Clouds::InitClouds(int) */

void __thiscall Background_Clouds::InitClouds(Background_Clouds *this,int param_1)

{
  uint uVar1;
  Cloud *pCVar2;
  ulong uVar3;
  
  *(int *)(this + 0x80) = param_1;
  if (*(void **)(this + 0x88) != (void *)0x0) {
    operator_delete__(*(void **)(this + 0x88));
    param_1 = *(int *)(this + 0x80);
    *(undefined8 *)(this + 0x88) = 0;
  }
  pCVar2 = operator_new__((ulong)(uint)param_1 * 0x1c);
  *(Cloud **)(this + 0x88) = pCVar2;
                    /* try { // try from 00afa67c to 00bfa693 has its CatchHandler @ 00afd64c */
  if ((param_1 != 0) &&
     (Cloud::Init(pCVar2,*(undefined8 *)(this + 0x90),*(undefined4 *)(this + 8),
                  *(undefined4 *)(this + 0xc)), 1 < *(uint *)(this + 0x80))) {
    uVar3 = 1;
    do {
                    /* try { // try from 00afa694 to 00bfa69f has its CatchHandler @ 00afdb78 */
      Cloud::Init((Cloud *)(*(long *)(this + 0x88) + uVar3 * 0x1c),*(undefined8 *)(this + 0x90),
                  *(undefined4 *)(this + 8),*(undefined4 *)(this + 0xc));
      uVar1 = (int)uVar3 + 1;
      uVar3 = (ulong)uVar1;
                    /* try { // try from 00afa6b0 to 00bfa6c3 has its CatchHandler @ 00afdbb0 */
    } while (uVar1 < *(uint *)(this + 0x80));
  }
  return;
}

