/* WARNING: Removing unreachable block (ram,0x00ae0870) */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* AvatarRenderData::AddParticleSnowFlake(CL_Rectf const&, CL_Vec2<float> const&, CL_Vec2<float>
   const&, float&, bool, bool, Tile*, NetAvatar*) */

void AvatarRenderData::AddParticleSnowFlake
               (CL_Rectf *param_1,CL_Vec2 *param_2,CL_Vec2 *param_3,float *param_4,bool param_5,
               bool param_6,Tile *param_7,NetAvatar *param_8)

{
  ushort uVar1;
  char cVar2;
  long lVar3;
  bool bVar4;
  bool bVar5;
  uint uVar6;
  undefined8 *puVar7;
  int *piVar8;
  uint uVar9;
  int iVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  float fVar14;
  float fVar15;
  float fVar16;
  undefined8 local_a8;
  long local_a0;
  undefined1 auStack_98 [8];
  long local_90;
  long local_88;

  lVar3 = ___stack_chk_guard;
  local_88 = ___stack_chk_guard;
  if ((param_7 == (Tile *)0x0) || (param_8 == (NetAvatar *)0x0)) goto LAB_00ae080c;
  if (*(long *)(*(long *)(param_8 + 0x220) + -0x18) == 0) {
    FUN_010edbf8(&local_90,"audio/splat.wav",auStack_98);
    NetAvatar::PlayPositioned(param_8,&local_90);
    puVar7 = (undefined8 *)(local_90 + -0x18);
    if (puVar7 != &DAT_016128d0) {
      piVar8 = (int *)(local_90 + -8);
      do {
        iVar10 = *piVar8;
        cVar2 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar8,0x10);
        if (bVar5) {
          *piVar8 = iVar10 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
                    /* try { // try from 00ae0868 to 00be086f has its CatchHandler @ 00ae0b50 */
      } while (cVar2 != '\0');
      goto LAB_00ae087c;
    }
  }
  else {
    FUN_010f1568(&local_a0,param_8 + 0x220);
    NetAvatar::PlayPositioned(param_8,&local_a0);
    puVar7 = (undefined8 *)(local_a0 + -0x18);
    if (puVar7 != &DAT_016128d0) {
      piVar8 = (int *)(local_a0 + -8);
      do {
        iVar10 = *piVar8;
        cVar2 = '\x01';
        bVar5 = (bool)ExclusiveMonitorPass(piVar8,0x10);
        if (bVar5) {
          *piVar8 = iVar10 + -1;
          cVar2 = ExclusiveMonitorsStatus();
        }
      } while (cVar2 != '\0');
LAB_00ae087c:
      if (iVar10 < 1) {
                    /* try { // try from 00ae0888 to 00be088f has its CatchHandler @ 00ae0c34 */
        operator_delete(puVar7);
      }
    }
  }
  local_a8 = 0;
  if (param_6) {
    fVar11 = *(float *)(param_8 + 0x10);
    fVar13 = *(float *)(param_8 + 8);
    uVar1 = *(ushort *)(param_7 + 8);
    fVar16 = *(float *)param_2;
    uVar6 = Tile::GetItemID(param_7);
                    /* try { // try from 00ae0660 to 00be066f has its CatchHandler @ 00ae0b18 */
                    /* try { // try from 00ae0670 to 00be0683 has its CatchHandler @ 00ae0b20 */
    uVar6 = uVar6 & 0xffff;
    fVar12 = ((float)(int)((*(float *)(param_7 + 0x20) - *(float *)(param_7 + 0x18)) * 0.5 +
                          (float)(int)((*(float *)(param_7 + 0x18) + *(float *)(param_7 + 0x20)) *
                                       0.5 * 0.03125) * 32.0) + 10.0) - (float)((uVar1 & 0x20) >> 2)
    ;
    fVar14 = (float)(int)((*(float *)(param_7 + 0x24) - *(float *)(param_7 + 0x1c)) * 0.5 +
                         (float)(int)((*(float *)(param_7 + 0x1c) + *(float *)(param_7 + 0x24)) *
                                      0.5 * 0.03125) * 32.0) + -2.0 + 10.0;
    if (uVar6 < 0x1812) {
      if (0x1141 < uVar6) {
        if (uVar6 != 0x1142) {
          uVar9 = 0x1160;
          goto LAB_00ae0760;
        }
        goto LAB_00ae0770;
      }
      if (uVar6 == 0xda) {
LAB_00ae0768:
        fVar15 = 1.0;
        goto LAB_00ae077c;
      }
      if (uVar6 == 0x28c) {
        if ((uVar1 & 0x20) == 0) {
          fVar12 = fVar12 + -6.0;
        }
        else {
          fVar12 = fVar12 + 6.0;
        }
      }
    }
    else {
                    /* try { // try from 00ae06a0 to 00be06ef has its CatchHandler @ 00ae0b50 */
      if ((uVar6 - 0x1812 < 0x2d) &&
         ((1L << ((ulong)(uVar6 - 0x1812) & 0x3f) & 0x100000000005U) != 0)) {
LAB_00ae0770:
        fVar15 = 2.0;
                    /* try { // try from 00ae0774 to 00be077f has its CatchHandler @ 00ae0c60 */
      }
      else {
        if (uVar6 != 0x18b4) {
          uVar9 = 0x1e3a;
LAB_00ae0760:
          if (uVar6 == uVar9) goto LAB_00ae0768;
          goto LAB_00ae0780;
        }
        fVar15 = 6.0;
      }
LAB_00ae077c:
      fVar14 = fVar14 + fVar15;
    }
LAB_00ae0780:
                    /* try { // try from 00ae0780 to 00be07b7 has its CatchHandler @ 00ae0c6c */
    bVar5 = (uVar1 & 0x20) != 0;
    fVar15 = 2.0;
    if (!bVar5) {
      fVar15 = 0.3;
    }
    bVar4 = fVar16 < fVar11 * 0.5 + fVar13;
    fVar11 = -3.0;
    if (!bVar4) {
      fVar11 = 3.0;
    }
    local_a8 = CONCAT44(fVar14 + *(float *)(param_3 + 4) * -20.0,
                        fVar11 * *(float *)param_3 + fVar12 + fVar15 * *(float *)param_3 * -5.0);
    fVar11 = 30.0;
    if (bVar4 == bVar5) {
      fVar11 = -30.0;
    }
  }
  else {
                    /* try { // try from 00ae06f8 to 00be06ff has its CatchHandler @ 00ae0c2c */
    fVar11 = -5.0;
    if (!param_5) {
      fVar11 = 5.0;
    }
                    /* try { // try from 00ae0708 to 00be070f has its CatchHandler @ 00ae0c3c */
    local_a8 = CONCAT44(*(float *)(param_1 + 0xc) + *(float *)(param_3 + 4) * -20.0,
                        fVar11 * *(float *)param_3 +
                        *(float *)param_1 + (*(float *)(param_1 + 8) - *(float *)param_1) * 0.5);
                    /* try { // try from 00ae0718 to 00be071f has its CatchHandler @ 00ae0c4c */
    fVar11 = 30.0;
  }
  *param_4 = fVar11;
  AddParticle_SplashShotgunBullets(0x41200000,&local_a8,param_2,param_3,0x108,0x109);
LAB_00ae080c:
  if (lVar3 != local_88) {
                    /* WARNING: Subroutine does not return */
    __stack_chk_fail();
  }
  return;
}
