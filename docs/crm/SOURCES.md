# CRM design evidence and limitations

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

Supplemental product references and abstracts outside the 299-paper count. These motivate hypotheses. They do not validate the proposed implementation.
- Model explicit associations in both directions and test conversion against existing records. [HubSpot associations](https://knowledge.hubspot.com/records/associate-records) and [Salesforce duplicate handling](https://help.salesforce.com/s/articleView?id=000385170&language=en_US&type=1)
- Separate leads from deals, require explicit transitions and retain loss reasons. [Frappe CRM](https://docs.frappe.io/crm/introduction), [Zoho Blueprint](https://help.zoho.com/portal/en/kb/crm/process-management/blueprint/articles/blueprint-building-blocks) and [Odoo lost opportunities](https://www.odoo.com/documentation/19.0/applications/sales/crm/pipeline/lost_opportunities.html)
- Evaluate acquisition, continuity and relationship exit across sales and service. [Payne and Frow](https://journals.sagepub.com/doi/10.1509/jmkg.2005.69.4.167) and [Reinartz et al.](https://journals.sagepub.com/doi/abs/10.1509/jmkr.41.3.293.35991)
- Test [CRM workflows by mode](WORKFLOWS.md) with solo and team operators. Measure wrong-party selection, recovery after a mode change, time to first reminder and missed opt-outs separately.

## Referenced from
[Customer management from inquiry to renewal](DESIGN.md)
