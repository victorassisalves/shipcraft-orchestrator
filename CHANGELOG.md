# Changelog

## [0.2.0](https://github.com/victorassisalves/shipcraft-orchestrator/compare/shipcraft-orchestrator-v0.1.0...shipcraft-orchestrator-v0.2.0) (2026-12-06)


### Features

* **cli:** orq run keeps an attempt journal and holds a run lock per checkout ([#18](https://github.com/victorassisalves/shipcraft-orchestrator/issues/18)) ([e20a338](https://github.com/victorassisalves/shipcraft-orchestrator/commit/e20a3381cd33874bc1b43ae9337af15bb45fae13))

## 0.1.0 (2026-12-06)


### Features

* **agent:** the agent runner port and the codex and claude adapter ([#10](https://github.com/victorassisalves/shipcraft-orchestrator/issues/10)) ([26b8a65](https://github.com/victorassisalves/shipcraft-orchestrator/commit/26b8a658088b21699cc57cafd217e99962cb17bf))
* **cli:** orq run --dry-run reads roles, status and the item ([#8](https://github.com/victorassisalves/shipcraft-orchestrator/issues/8)) ([b1cdc6c](https://github.com/victorassisalves/shipcraft-orchestrator/commit/b1cdc6c5dbd3e257d0704c5041eab46045659efb))
* **cli:** orq run creates the item branch, starts the RED and commits its handover ([#11](https://github.com/victorassisalves/shipcraft-orchestrator/issues/11)) ([8af99b7](https://github.com/victorassisalves/shipcraft-orchestrator/commit/8af99b7cdb959e0a1293381982a52699d4228d4b))
* **cli:** orq run opens the PR, reads CI and review, and waits for the merge click ([#14](https://github.com/victorassisalves/shipcraft-orchestrator/issues/14)) ([3d1f4b6](https://github.com/victorassisalves/shipcraft-orchestrator/commit/3d1f4b64ddb487aaab6181175d51fea77c3537b9))
* **cli:** orq run starts the GREEN and stops at pr once the lock is closed ([#12](https://github.com/victorassisalves/shipcraft-orchestrator/issues/12)) ([8e75fd7](https://github.com/victorassisalves/shipcraft-orchestrator/commit/8e75fd7e11b7bfb5288d2031f03502655f04dc7f))
* **cli:** orq run takes the mechanical lane ([#15](https://github.com/victorassisalves/shipcraft-orchestrator/issues/15)) ([e71a090](https://github.com/victorassisalves/shipcraft-orchestrator/commit/e71a0906f9ecd657351f8e0c12b028d657b29f61))
* **cli:** orq stops the running agent session when it is interrupted ([#13](https://github.com/victorassisalves/shipcraft-orchestrator/issues/13)) ([042d9f7](https://github.com/victorassisalves/shipcraft-orchestrator/commit/042d9f72856b2055767864d16ee947dea750d7c3))
* **core:** CI and review rounds tied to the commit SHA ([#7](https://github.com/victorassisalves/shipcraft-orchestrator/issues/7)) ([0d720fb](https://github.com/victorassisalves/shipcraft-orchestrator/commit/0d720fb545a431b833e6a7760cf50a360ebc7cb9))
* **core:** item state machine, the straight path ([#3](https://github.com/victorassisalves/shipcraft-orchestrator/issues/3)) ([3bf9250](https://github.com/victorassisalves/shipcraft-orchestrator/commit/3bf92505c1347238c301c6ef4ed11d8b7512efdf))
