
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Growch::DrawCloud(int, CL_Vec2<float>) */

void __thiscall Background_Growch::DrawCloud(Background_Growch *this,int param_1,float *param_3)

{
  long lVar1;
  float fVar2;
  float fVar3;
  float fVar4;
  float fVar5;
  float local_70;
  float fStack_6c;
  long local_68;
  
  lVar1 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
                    /* try { // try from 00b0805c to 00c0806f has its CatchHandler @ 00b085f8 */
                    /* try { // try from 00b08070 to 00c0807f has its CatchHandler @ 00b08460 */
  fVar4 = *(float *)(this + 0x20);
                    /* try { // try from 00b08080 to 00c08577 has its CatchHandler @ 00b07c14 */
  fVar5 = fVar4 * 0.001953125;
  fVar2 = (float)(int)((float)(param_1 + 1) * -0.2 * *param_3 * *(float *)(this + 0x28) -
                      fVar5 * *(float *)(this + (long)param_1 * 4 + 0x128));
  do {
    fVar3 = fVar2;
    fVar2 = fVar5 * 512.0 + fVar3;
  } while (fVar2 < 0.0);
  if (fVar3 <= fVar4) {
    do {
      local_70 = fVar5;
      fStack_6c = fVar5;
      Surface::BlitScaled(fVar3,fVar5 * -20.0,0,*(long *)(this + 0xb0) + (long)param_1 * 0x60,
                          &local_70,0,0xffffffff,0);
      fVar3 = fVar5 * 512.0 + fVar3;
    } while (fVar3 <= fVar4);
  }
  if (lVar1 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

