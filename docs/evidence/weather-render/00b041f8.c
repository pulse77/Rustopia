/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* SpookyBat::Render() */

void __thiscall SpookyBat::Render(SpookyBat *this)

{
  int iVar1;
  long lVar2;
  long lVar3;
  undefined8 uVar4;
  undefined4 local_38;
  undefined4 uStack_34;
  undefined4 local_30;
  undefined4 uStack_2c;
  long local_28;

  lVar2 = ___stack_chk_guard;
  local_28 = ___stack_chk_guard;
  if ((0.0 <= *(float *)(this + 8)) && (*(float *)(this + 8) == 0.0)) {
    lVar3 = GetWorldRenderer();
    uVar4 = ParticleSystem::GetImageSurface((ParticleSystem *)(lVar3 + 200));
    local_30 = *(undefined4 *)(this + 0x1c);
    iVar1 = 4;
    if ((int)(*(float *)(this + 0x14) * 4.0) < 3) {
      iVar1 = (int)(*(float *)(this + 0x14) * 4.0) + 3;
    }
    local_38 = 0;
    uStack_34 = 0;
    uStack_2c = local_30;
    SurfaceAnim::BlitRotatedAnim
              (*(undefined4 *)this,*(undefined4 *)(this + 4),*(undefined4 *)(this + 0x18),uVar4,
               iVar1,3,&local_30,1,0xffffffff,&local_38,0,0,0);
  }
  if (lVar2 == local_28) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
