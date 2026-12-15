/* Background_Maw::Update() */

void __thiscall Background_Maw::Update(Background_Maw *this)

{
  float fVar1;
  long lVar2;
  GameLogicComponent *this_00;
  int iVar3;
  float fVar4;
  ParticleSystem *pPVar5;
  undefined8 uVar6;
  float fVar7;
  float fVar8;
  float fVar9;

  lVar2 = GetBaseApp();
  fVar9 = (float)*(int *)(lVar2 + 0x308) / 1000.0;
  *(float *)(this + 0xa4) = *(float *)(this + 0xa4) + fVar9;
  this_00 = (GameLogicComponent *)GetGameLogic();
  lVar2 = GameLogicComponent::GetTileMap(this_00);
  fVar4 = 0.5;
  fVar8 = (float)*(int *)(lVar2 + 8) * 32.0;
  fVar7 = (float)*(int *)(lVar2 + 0xc) * 32.0;
  fVar1 = *(float *)(this + 0xa4);
  if (*(float *)(this + 0xa4) <= 0.5) goto joined_r0x00b0525c;
  *(undefined4 *)(this + 0xa4) = 0x3f000000;
  do {
    *(float *)(this + 0xa4) = fVar4 + -0.05;
    *(int *)(this + 0x9c) = *(int *)(this + 0x9c) + 1;
    lVar2 = GetWorldRenderer();
    pPVar5 = (ParticleSystem *)RandomRangeFloat(0.0,fVar8);
    uVar6 = RandomRangeFloat(0.0,fVar7);
    ParticleSystem::Add(pPVar5,uVar6,0,0,0,lVar2 + 200,0x36,0);
    fVar1 = *(float *)(this + 0xa4);
joined_r0x00b0525c:
    fVar4 = fVar1;
  } while (0.05 < fVar4);
  lVar2 = GetApp();
  if (0.25 < *(float *)(lVar2 + 0x1108)) {
    iVar3 = *(int *)(this + 0x9c);
    if (iVar3 < 0xb) {
      if (iVar3 < 5) goto LAB_00b0535c;
    }
    else {
      iVar3 = 10;
      *(undefined4 *)(this + 0x9c) = 10;
    }
    do {
      *(int *)(this + 0x9c) = iVar3 + -5;
                    /* catch() { ... } // from try @ 00b04b34 with catch @ 00b05328
                       catch() { ... } // from try @ 00b04bd8 with catch @ 00b05328
                       catch() { ... } // from try @ 00b04c88 with catch @ 00b05328
                       catch() { ... } // from try @ 00b04dfc with catch @ 00b05328
                       catch() { ... } // from try @ 00b04e74 with catch @ 00b05328 */
      lVar2 = GetWorldRenderer();
      ParticleSystem::Add((ParticleSystem *)((fVar8 + 0.0) * 0.5),fVar7 * 0.25,0,0,0,lVar2 + 200,
                          0x38,0);
      iVar3 = *(int *)(this + 0x9c);
    } while (4 < iVar3);
  }
LAB_00b0535c:
                    /* catch() { ... } // from try @ 00b04ba4 with catch @ 00b0537c */
  fVar4 = fVar9 * 45.0 + *(float *)(this + 0xa0);
  if (360.0 <= fVar4) {
    fVar4 = fVar4 + -360.0;
  }
  *(float *)(this + 0xa0) = fVar4;
                    /* catch() { ... } // from try @ 00b04dac with catch @ 00b05398 */
  return;
}
